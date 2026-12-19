// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use ever_advisory_lock::{Domain, DomainRegistry, Fence, LockKey, Member};
use ever_errors::{DomainError, ErrorDetail, ErrorDetails, InvalidError};
use ever_schedule::{Cron, Schedule, Timestamp};
use std::fmt;
use std::future::Future;

/// Shortest lease worth issuing. Below this a holder is likelier to be outrun by its own work than
/// to finish inside the term. Recorded as a decision in `DRAFT-NOTES.md`.
pub const MIN_LEASE_MS: i64 = 1_000;

/// Longest lease worth issuing. A holder that needs longer must renew, so a crash leaves a bounded
/// window in which nobody does the work.
pub const MAX_LEASE_MS: i64 = 3_600_000;

/// Longest holder identity, so it fits one indexed column and one log line.
pub const MAX_HOLDER_BYTES: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeaseError {
    /// Holder identity rejected.
    InvalidHolder,
    /// Lease term outside [`MIN_LEASE_MS`] to [`MAX_LEASE_MS`].
    InvalidTerm,
    /// Instant or expiry outside the representable range.
    InvalidInstant,
    /// Fence rejected by [`ever_advisory_lock::Fence`].
    InvalidFence,
    /// The row read does not belong to the resource being taken.
    MismatchedResource,
    /// The job is not a domain in the published key-space registry, so no lease may be taken for it.
    UnregisteredJob,
    /// The lease host could not read or write.
    Host,
}

impl LeaseError {
    /// Stable domain error code for the shared error envelope.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidHolder => "LEASE_HOLDER_INVALID",
            Self::InvalidTerm => "LEASE_TERM_INVALID",
            Self::InvalidInstant => "LEASE_INSTANT_INVALID",
            Self::InvalidFence => "LEASE_FENCE_INVALID",
            Self::MismatchedResource => "LEASE_RESOURCE_MISMATCH",
            Self::UnregisteredJob => "LEASE_JOB_UNREGISTERED",
            Self::Host => "LEASE_HOST_FAILED",
        }
    }
}

impl fmt::Display for LeaseError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::InvalidHolder => "Expected a bounded holder identity.",
            Self::InvalidTerm => "Expected a lease term inside the supported range.",
            Self::InvalidInstant => "Expected a representable epoch millisecond instant.",
            Self::InvalidFence => "Expected a positive safe integer fence.",
            Self::MismatchedResource => "The lease row is for another resource.",
            Self::UnregisteredJob => "This job is not a registered lock domain.",
            Self::Host => "The lease host failed.",
        })
    }
}

impl std::error::Error for LeaseError {}

impl TryFrom<LeaseError> for DomainError {
    type Error = InvalidError;

    fn try_from(error: LeaseError) -> Result<Self, Self::Error> {
        Self::new(error.code(), error.to_string(), ErrorDetails::new())
    }
}

/// Which worker holds a lease.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HolderId(String);

impl HolderId {
    /// Validates `[A-Za-z0-9][A-Za-z0-9._:-]{0,63}`. Rejection is [`LeaseError::InvalidHolder`].
    pub fn new(value: &str) -> Result<Self, LeaseError> {
        let bytes = value.as_bytes();
        if bytes.is_empty()
            || bytes.len() > MAX_HOLDER_BYTES
            || !bytes
                .first()
                .is_some_and(|byte| byte.is_ascii_alphanumeric())
            || !bytes.iter().all(|byte| {
                byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b':' | b'-')
            })
        {
            return Err(LeaseError::InvalidHolder);
        }
        Ok(Self(value.to_owned()))
    }

    /// The identity as stored.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for HolderId {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(&self.0)
    }
}

/// The durable lease row: one resource, one holder, one fence, one expiry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lease {
    key: LockKey,
    holder: HolderId,
    fence: Fence,
    expires_at_ms: i64,
}

impl Lease {
    /// Builds a lease row. The expiry is an absolute epoch-millisecond instant the host read from
    /// its own clock, never one computed here.
    pub fn new(
        key: LockKey,
        holder: HolderId,
        fence: Fence,
        expires_at_ms: i64,
    ) -> Result<Self, LeaseError> {
        if expires_at_ms <= 0 {
            return Err(LeaseError::InvalidInstant);
        }
        Ok(Self {
            key,
            holder,
            fence,
            expires_at_ms,
        })
    }

    /// The advisory resource this lease guards.
    #[must_use]
    pub const fn key(&self) -> LockKey {
        self.key
    }

    /// The worker that holds it.
    #[must_use]
    pub const fn holder(&self) -> &HolderId {
        &self.holder
    }

    /// The token only this holder has until the row is read again.
    #[must_use]
    pub const fn fence(&self) -> Fence {
        self.fence
    }

    /// Absolute expiry in epoch milliseconds.
    #[must_use]
    pub const fn expires_at_ms(&self) -> i64 {
        self.expires_at_ms
    }
}

/// One lease acquisition attempt, with the facts the host read under the advisory lock.
#[derive(Clone, Copy, Debug)]
pub struct Take<'a> {
    /// The resource being taken.
    pub key: LockKey,
    /// The worker asking.
    pub holder: &'a HolderId,
    /// The lease row that was current when it was read, if any.
    pub current: Option<&'a Lease>,
    /// The instant the host read, in epoch milliseconds.
    pub now_ms: i64,
    /// Requested term.
    pub term_ms: i64,
    /// What `pg_try_advisory_lock` answered for [`Take::key`].
    pub lock_granted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TakeOutcome {
    /// The lease is this worker's. Carry [`Lease::fence`] with every write.
    Granted(Lease),
    /// Another worker holds a live lease. Wait; do no part of the work.
    Held {
        /// Who holds it.
        holder: HolderId,
        /// Their current fence.
        fence: Fence,
        /// When their term ends.
        expires_at_ms: i64,
    },
    /// The advisory lock was not obtained, so nothing was read and nothing was written.
    Busy,
}

/// Takes a lease.
///
/// `lock_granted` is the answer from `pg_try_advisory_lock`, which PostgreSQL documents as
/// returning "false without waiting if the lock cannot be acquired immediately": a busy lock is
/// reported as [`TakeOutcome::Busy`] and nothing changes. A live lease held by someone else is
/// reported with its expiry so the caller can back off. An expired lease is taken by whoever wins
/// the advisory lock, which is the resume step of `13-conformance.md:55` (J08).
///
/// Every grant raises the fence by one above the fence just read, including a grant to the same
/// holder. That is what makes an older holder provably stale: any write still carrying the previous
/// token is refused by [`HolderProof::evaluate`], so a worker that was resumed after a pause cannot
/// overwrite the work of the worker that took the resource over from it.
pub fn try_take(take: Take<'_>) -> Result<TakeOutcome, LeaseError> {
    if !(MIN_LEASE_MS..=MAX_LEASE_MS).contains(&take.term_ms) {
        return Err(LeaseError::InvalidTerm);
    }
    if take.now_ms <= 0 {
        return Err(LeaseError::InvalidInstant);
    }
    if !take.lock_granted {
        return Ok(TakeOutcome::Busy);
    }
    if take
        .current
        .is_some_and(|current| current.key() != take.key)
    {
        return Err(LeaseError::MismatchedResource);
    }
    let expires_at_ms = take
        .now_ms
        .checked_add(take.term_ms)
        .ok_or(LeaseError::InvalidInstant)?;
    let fence = match take.current {
        Some(current) => {
            if current.holder() != take.holder && take.now_ms < current.expires_at_ms() {
                return Ok(TakeOutcome::Held {
                    holder: current.holder().clone(),
                    fence: current.fence(),
                    expires_at_ms: current.expires_at_ms(),
                });
            }
            Fence::next_after(Some(current.fence())).map_err(|_| LeaseError::InvalidFence)?
        }
        None => Fence::next_after(None).map_err(|_| LeaseError::InvalidFence)?,
    };
    Ok(TakeOutcome::Granted(Lease {
        key: take.key,
        holder: take.holder.clone(),
        fence,
        expires_at_ms,
    }))
}

/// What a holder presented, checked against the row the host just read.
#[derive(Clone, Debug)]
pub struct HolderProof<'a> {
    /// The current row for this resource.
    pub record: &'a Lease,
    /// The token the holder carries.
    pub token: Fence,
    /// The identity the holder claims.
    pub holder: &'a HolderId,
    /// The instant the check runs, in epoch milliseconds.
    pub now_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeaseProof {
    /// Still the holder, still inside the term.
    Valid {
        /// The token that was accepted.
        fence: Fence,
        /// When this proof stops being true.
        expires_at_ms: i64,
    },
    /// Someone else took the resource after this token was issued. This is the case fencing exists
    /// for.
    Superseded {
        /// The token the current holder has.
        current_fence: Fence,
        /// Who holds it now.
        current_holder: HolderId,
    },
    /// Nobody renewed in time.
    Expired {
        /// When the term ended.
        expires_at_ms: i64,
        /// The instant that proved it.
        now_ms: i64,
    },
    /// The presented identity does not own the row the token came from.
    WrongHolder {
        /// Who the row says owns it.
        record_holder: HolderId,
    },
}

impl LeaseProof {
    /// Stable domain error code.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Valid { .. } => "LEASE_VALID",
            Self::Superseded { .. } => "LEASE_SUPERSEDED",
            Self::Expired { .. } => "LEASE_EXPIRED",
            Self::WrongHolder { .. } => "LEASE_HOLDER_MISMATCH",
        }
    }

    /// True only for [`LeaseProof::Valid`].
    #[must_use]
    pub fn is_valid(&self) -> bool {
        matches!(self, Self::Valid { .. })
    }

    /// Turns a failed proof into the denial a caller returns.
    pub fn try_admit(&self) -> Result<(), LeaseDenial> {
        if self.is_valid() {
            return Ok(());
        }
        Err(LeaseDenial {
            proof: self.clone(),
        })
    }
}

impl fmt::Display for LeaseProof {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Valid { fence, .. } => write!(out, "lease valid at fence {}", fence.get()),
            Self::Superseded {
                current_fence,
                current_holder,
            } => write!(
                out,
                "lease superseded by {current_holder} at fence {}",
                current_fence.get()
            ),
            Self::Expired {
                expires_at_ms,
                now_ms,
            } => write!(out, "lease expired at {expires_at_ms}, checked at {now_ms}"),
            Self::WrongHolder { record_holder } => write!(out, "lease belongs to {record_holder}"),
        }
    }
}

/// A refused write under a lease that is no longer current.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeaseDenial {
    /// Why the proof failed.
    pub proof: LeaseProof,
}

impl fmt::Display for LeaseDenial {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{}", self.proof)
    }
}

impl std::error::Error for LeaseDenial {}

impl TryFrom<LeaseDenial> for DomainError {
    type Error = InvalidError;

    fn try_from(denial: LeaseDenial) -> Result<Self, Self::Error> {
        let mut details = ErrorDetails::new();
        match &denial.proof {
            LeaseProof::Valid { .. } => {}
            LeaseProof::Superseded {
                current_fence,
                current_holder,
            } => {
                details.insert(
                    "currentFence".to_owned(),
                    ErrorDetail::Number(current_fence.get() as f64),
                );
                details.insert(
                    "currentHolder".to_owned(),
                    ErrorDetail::Text(current_holder.to_string()),
                );
            }
            LeaseProof::Expired {
                expires_at_ms,
                now_ms,
            } => {
                details.insert(
                    "expiresAt".to_owned(),
                    ErrorDetail::Number(*expires_at_ms as f64),
                );
                details.insert("now".to_owned(), ErrorDetail::Number(*now_ms as f64));
            }
            LeaseProof::WrongHolder { record_holder } => {
                details.insert(
                    "recordHolder".to_owned(),
                    ErrorDetail::Text(record_holder.to_string()),
                );
            }
        }
        Self::new(denial.proof.code(), denial.to_string(), details)
    }
}

impl HolderProof<'_> {
    /// Decides whether the presented token is still the current one.
    ///
    /// The fence is checked first, because fencing is what the requirement names: a token that is no
    /// longer current is refused as [`LeaseProof::Superseded`] whoever presents it, with the current
    /// holder and fence in the answer, so the evidence "verify fencing" asks for is in the denial.
    /// `13-conformance.md:55` (J08) is that case: the old lease expires, the work resumes under a new
    /// lease, and the stale completion is replayed. Identity is checked next, so a token that *is*
    /// current but belongs to another worker is reported as [`LeaseProof::WrongHolder`] rather than as
    /// a fencing failure, and the term is decided last.
    #[must_use]
    pub fn evaluate(&self) -> LeaseProof {
        if !self.token.admits(self.record.fence()) {
            return LeaseProof::Superseded {
                current_fence: self.record.fence(),
                current_holder: self.record.holder().clone(),
            };
        }
        if self.record.holder() != self.holder {
            return LeaseProof::WrongHolder {
                record_holder: self.record.holder().clone(),
            };
        }
        if self.now_ms >= self.record.expires_at_ms() {
            return LeaseProof::Expired {
                expires_at_ms: self.record.expires_at_ms(),
                now_ms: self.now_ms,
            };
        }
        LeaseProof::Valid {
            fence: self.record.fence(),
            expires_at_ms: self.record.expires_at_ms(),
        }
    }
}

/// Extends a lease the holder can still prove.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RenewOutcome {
    /// Same holder, same fence, later expiry.
    Extended(Lease),
    /// The holder could not prove the lease, for the stated reason.
    Denied(LeaseProof),
    /// Requested term outside [`MIN_LEASE_MS`] to [`MAX_LEASE_MS`].
    InvalidTerm,
}

/// Renews a lease.
///
/// The fence never changes on renewal: a fence distinguishes holders, not renewals, so a renewed
/// holder keeps writing with the token it already carries and a renewal can never be used to dodge
/// a proof.
#[must_use]
pub fn renew(
    record: &Lease,
    holder: &HolderId,
    token: Fence,
    now_ms: i64,
    term_ms: i64,
) -> RenewOutcome {
    if !(MIN_LEASE_MS..=MAX_LEASE_MS).contains(&term_ms) {
        return RenewOutcome::InvalidTerm;
    }
    let proof = HolderProof {
        record,
        token,
        holder,
        now_ms,
    }
    .evaluate();
    match proof {
        LeaseProof::Valid { fence, .. } => match now_ms.checked_add(term_ms) {
            Some(expires_at_ms) => RenewOutcome::Extended(Lease {
                key: record.key(),
                holder: holder.clone(),
                fence,
                expires_at_ms,
            }),
            None => RenewOutcome::Denied(LeaseProof::Expired {
                expires_at_ms: record.expires_at_ms(),
                now_ms,
            }),
        },
        denied => RenewOutcome::Denied(denied),
    }
}

/// The durable side, which the product adapter implements.
///
/// One session is one database session that already holds the advisory lock for the resource, so
/// reading the lease row and writing the new one cannot interleave with another worker. PostgreSQL
/// documents session-level advisory locks as held "until explicitly released or the session ends",
/// which is what makes that true for the whole cycle.
pub trait LeaseSession: Send {
    /// The current row for this resource, if any.
    fn current(&mut self) -> impl Future<Output = Result<Option<Lease>, LeaseError>> + Send;
    /// Writes this lease as the current row.
    fn claim(&mut self, lease: &Lease) -> impl Future<Output = Result<(), LeaseError>> + Send;
    /// Gives the lease up early, under the holder's token.
    fn release(
        &mut self,
        holder: &HolderId,
        token: Fence,
    ) -> impl Future<Output = Result<(), LeaseError>> + Send;
}

/// Takes the advisory lock and hands back the session that holds it.
pub trait LeaseHost: Send {
    /// A session that holds the advisory lock for one resource.
    type Session<'a>: LeaseSession
    where
        Self: 'a;

    /// `pg_try_advisory_lock` for this key, then a session on that same connection. The boolean is
    /// what PostgreSQL answered; `false` means another worker holds the lock.
    fn acquire(
        &mut self,
        key: LockKey,
    ) -> impl Future<Output = Result<(Self::Session<'_>, bool), LeaseError>> + Send;
}

/// Why a full lease cycle did not produce a lease.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HoldFailure {
    /// Another worker holds a live lease.
    Held {
        /// Who holds it.
        holder: HolderId,
        /// Their current fence.
        fence: Fence,
        /// When their term ends.
        expires_at_ms: i64,
    },
    /// The advisory lock was busy.
    Busy,
    /// The host failed, or the facts it read disagreed with the resource asked for.
    Host(LeaseError),
}

impl fmt::Display for HoldFailure {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Held {
                holder,
                expires_at_ms,
                ..
            } => write!(out, "held by {holder} until {expires_at_ms}"),
            Self::Busy => out.write_str("the advisory lock is busy"),
            Self::Host(error) => write!(out, "{error}"),
        }
    }
}

impl std::error::Error for HoldFailure {}

/// Takes a lease end to end: advisory lock, read, raise the fence, write.
///
/// The advisory lock comes first because the lease row alone is not a guard: PostgreSQL documents
/// `pg_try_advisory_lock` as returning "false without waiting", which is what stops a crowd of
/// workers from all reading the row and then racing to write it.
pub async fn hold_lease(
    host: &mut impl LeaseHost,
    key: LockKey,
    holder: &HolderId,
    now_ms: i64,
    term_ms: i64,
) -> Result<Lease, HoldFailure> {
    let (mut session, granted) = host.acquire(key).await.map_err(HoldFailure::Host)?;
    if !granted {
        return Err(HoldFailure::Busy);
    }
    let current = session.current().await.map_err(HoldFailure::Host)?;
    match try_take(Take {
        key,
        holder,
        current: current.as_ref(),
        now_ms,
        term_ms,
        lock_granted: true,
    }) {
        Ok(TakeOutcome::Granted(lease)) => {
            session.claim(&lease).await.map_err(HoldFailure::Host)?;
            Ok(lease)
        }
        Ok(TakeOutcome::Held {
            holder,
            fence,
            expires_at_ms,
        }) => Err(HoldFailure::Held {
            holder,
            fence,
            expires_at_ms,
        }),
        Ok(TakeOutcome::Busy) => Err(HoldFailure::Busy),
        Err(error) => Err(HoldFailure::Host(error)),
    }
}

/// One firing of one job, which is the unit a worker lease is taken for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Occurrence {
    /// The instant the slot fires.
    pub at: Timestamp,
    /// The lock member name for this slot, the RFC 3339 text `ever-schedule` prints.
    pub label: String,
}

/// Labels one occurrence so exactly one worker can hold its lease.
#[must_use]
pub fn occurrence(at: Timestamp) -> Occurrence {
    Occurrence {
        at,
        label: at.to_string(),
    }
}

/// The next slot of a job and its lease label.
///
/// `spec/schedule/README.md:13` requires "the same database release for every preview, dispatcher
/// and worker", and ADR-008 (`adr/008-rust-modules.md:15`) says two processes "cannot both own the
/// same write or background job". Labeling the occurrence rather than the job is what turns that
/// into one winner per slot: two workers racing on the same slot derive the same lock member, and a
/// worker that arrives late for a slot derives the next one, never the one it missed.
pub fn next_occurrence(schedule: &Schedule, cron: &Cron) -> Option<Occurrence> {
    schedule.next_cron(cron).map(occurrence)
}

/// The advisory lock key for one occurrence of one job.
///
/// The key comes from the published key-space registry, so a job that nobody allocated is
/// [`LeaseError::UnregisteredJob`] rather than a key derived from whatever seed the caller happened
/// to have: two processes that disagree about the seed would otherwise each own a slot.
pub fn occurrence_key(
    job: &Domain,
    occurrence: &Occurrence,
    registry: &DomainRegistry,
) -> Result<LockKey, LeaseError> {
    let member = Member::new(&occurrence.label).map_err(|_| LeaseError::InvalidInstant)?;
    registry
        .key_for(job, &member)
        .map_err(|_| LeaseError::UnregisteredJob)
}
