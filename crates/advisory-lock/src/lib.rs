// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

mod pg;
mod published;
mod registry;
mod session;

pub use pg::{Seed, hash_bytes_extended, hashtext_extended};
pub use published::{
    DomainRegistry, REGISTRY_VERSION, RegisteredDomain, RegisteredProduct, RegistryError,
    SEED_HEX_LEN, load_registry,
};
pub use registry::{Collision, LockRegistry, RegisterError, Registration};
pub use session::{AcquireOutcome, LockScope, ReleaseOutcome, SessionLocks};

use ever_concurrency::{MAX_VERSION, Version};
use ever_errors::{DomainError, ErrorDetails, InvalidError};
use std::fmt;

/// Largest fencing token both runtimes can compare exactly.
///
/// This is the safe-integer bound `ever-concurrency` publishes for row revisions, so a fence can
/// be stored in a `bigint` column, compared in NestJS and matched against an `If-Match` style
/// predicate without a second rule for the limit.
pub const MAX_FENCE: u64 = MAX_VERSION;

/// Joins a domain and a member into the name PostgreSQL hashes. A domain never contains it, so
/// the first one in `<domain>:<member>` always ends the domain and the join is unambiguous even
/// when a member carries it.
pub const NAME_SEPARATOR: char = ':';

/// Domain names stay short and plain so they survive a `pg_locks` inspection and a log line.
pub const MAX_DOMAIN_BYTES: usize = 32;

/// Member names are bounded so one hashed name never exceeds a single `text` argument the
/// database has to copy for every lock request.
pub const MAX_MEMBER_BYTES: usize = 512;

/// Documented collision bound for one domain in one key space. See [`LockKey`] for the rule.
pub const MAX_MEMBERS_PER_DOMAIN: usize = 1_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockError {
    /// Domain name rejected.
    InvalidDomain,
    /// Member name rejected.
    InvalidMember,
    /// The domain already holds the maximum number of registered members.
    MemberLimit,
    /// A request fingerprint was not 64 lowercase hex digits.
    InvalidFingerprint,
    /// A key was used in a space its domain never registered.
    SpaceMismatch,
    /// A fence was zero or above [`MAX_FENCE`].
    FenceInvalid,
    /// The next fence for this key is outside [`MAX_FENCE`].
    FenceExhausted,
}

impl LockError {
    /// Stable domain error code for the shared error envelope.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidDomain => "LOCK_DOMAIN_INVALID",
            Self::InvalidMember => "LOCK_MEMBER_INVALID",
            Self::MemberLimit => "LOCK_MEMBER_LIMIT",
            Self::InvalidFingerprint => "LOCK_FINGERPRINT_INVALID",
            Self::SpaceMismatch => "LOCK_KEY_SPACE_MISMATCH",
            Self::FenceInvalid => "LOCK_FENCE_INVALID",
            Self::FenceExhausted => "LOCK_FENCE_EXHAUSTED",
        }
    }
}

impl fmt::Display for LockError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::InvalidDomain => "Expected a lowercase domain name.",
            Self::InvalidMember => "Expected a bounded member name.",
            Self::MemberLimit => "This domain has too many registered members.",
            Self::InvalidFingerprint => "Expected 64 lowercase hex digits.",
            Self::SpaceMismatch => "This key space is not registered for the domain.",
            Self::FenceInvalid => "Expected a positive safe integer fence.",
            Self::FenceExhausted => "The next fence is outside the safe integer range.",
        })
    }
}

impl std::error::Error for LockError {}

impl TryFrom<LockError> for DomainError {
    type Error = InvalidError;

    fn try_from(error: LockError) -> Result<Self, Self::Error> {
        Self::new(error.code(), error.to_string(), ErrorDetails::new())
    }
}

/// Which of the two PostgreSQL advisory-lock key spaces a lock lives in.
///
/// PostgreSQL 19 §9.29.10: a resource is "identified either by a single 64-bit key value or two
/// 32-bit key values (note that these two key spaces do not overlap)". A number that looks the
/// same in both forms names two different locks, so a domain must declare its space once and
/// every key derived for it must come from that space.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum KeySpace {
    /// `pg_advisory_lock(key bigint)` and its four siblings.
    BigInt,
    /// `pg_advisory_lock(key1 integer, key2 integer)` and its four siblings.
    Pair,
}

impl KeySpace {
    /// The SQL form PostgreSQL documents for this space.
    #[must_use]
    pub const fn pg_form(self) -> &'static str {
        match self {
            Self::BigInt => "pg_advisory_lock(key bigint)",
            Self::Pair => "pg_advisory_lock(key1 integer, key2 integer)",
        }
    }
}

impl fmt::Display for KeySpace {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::BigInt => "bigint",
            Self::Pair => "pair",
        })
    }
}

/// One advisory lock resource, kept with the key space it belongs to.
///
/// Collision rule for this draft, stated once and enforced by [`LockRegistry`]:
/// 1. A resource is `(space, key)`. Two resources in different spaces never conflict, because
///    PostgreSQL keeps them in two key spaces.
/// 2. Inside one space the 64-bit key is the whole identity, so two different `(domain, member)`
///    pairs that hash to the same key would share one lock silently. [`LockRegistry`] refuses the
///    second registration and names both pairs.
/// 3. The bound a domain must respect so a collision stays improbable: [`MAX_MEMBERS_PER_DOMAIN`]
///    members in one space, which keeps the birthday probability of a collision inside that
///    domain below `n² / 2⁶⁴` ≈ 5.4 × 10⁻⁸. Registration beyond the bound fails with
///    [`LockError::MemberLimit`] instead of accepting an unbounded key space.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LockKey {
    space: KeySpace,
    high: i32,
    low: i32,
}

impl LockKey {
    /// A key in the 64-bit space, exactly as PostgreSQL stores the `bigint` argument.
    #[must_use]
    pub const fn from_big_int(key: i64) -> Self {
        Self {
            space: KeySpace::BigInt,
            high: (key >> 32) as i32,
            low: (key & 0xFFFF_FFFF) as u32 as i32,
        }
    }

    /// A key in the two-32-bit space. `key1` is the first argument PostgreSQL takes.
    #[must_use]
    pub const fn from_pair(key1: i32, key2: i32) -> Self {
        Self {
            space: KeySpace::Pair,
            high: key1,
            low: key2,
        }
    }

    /// The key space this resource lives in.
    #[must_use]
    pub const fn space(self) -> KeySpace {
        self.space
    }

    /// The `bigint` argument, or `None` for a pair-space key.
    #[must_use]
    pub const fn bigint(self) -> Option<i64> {
        match self.space {
            KeySpace::BigInt => Some(((self.high as i64) << 32) | (self.low as u32 as i64)),
            KeySpace::Pair => None,
        }
    }

    /// The `(key1, key2)` arguments, or `None` for a bigint-space key.
    #[must_use]
    pub const fn pair(self) -> Option<(i32, i32)> {
        match self.space {
            KeySpace::BigInt => None,
            KeySpace::Pair => Some((self.high, self.low)),
        }
    }

    /// `SELECT pg_try_advisory_lock(…)`: returns `true` when the lock is taken immediately and
    /// `false` without waiting when it is not available (§9.29.10).
    #[must_use]
    pub fn try_acquire_sql(self) -> String {
        match (self.space, self.bigint(), self.pair()) {
            (KeySpace::BigInt, Some(key), _) => format!("SELECT pg_try_advisory_lock({key});"),
            (KeySpace::Pair, _, Some((key1, key2))) => {
                format!("SELECT pg_try_advisory_lock({key1}, {key2});")
            }
            (KeySpace::Pair, _, None) | (KeySpace::BigInt, None, _) => String::new(),
        }
    }

    /// `SELECT pg_advisory_unlock(…)`: `false` plus an SQL warning when the lock was not held.
    #[must_use]
    pub fn release_sql(self) -> String {
        match (self.space, self.bigint(), self.pair()) {
            (KeySpace::BigInt, Some(key), _) => format!("SELECT pg_advisory_unlock({key});"),
            (KeySpace::Pair, _, Some((key1, key2))) => {
                format!("SELECT pg_advisory_unlock({key1}, {key2});")
            }
            (KeySpace::Pair, _, None) | (KeySpace::BigInt, None, _) => String::new(),
        }
    }

    /// Text for logs and evidence. Never contains a secret or a row value.
    #[must_use]
    pub fn describe(self) -> String {
        match (self.space, self.bigint(), self.pair()) {
            (KeySpace::BigInt, Some(key), _) => format!("advisory bigint {key}"),
            (KeySpace::Pair, _, Some((key1, key2))) => format!("advisory pair ({key1}, {key2})"),
            (KeySpace::Pair, _, None) | (KeySpace::BigInt, None, _) => "advisory".to_owned(),
        }
    }
}

/// A lock namespace one product owns, such as `release`, `demand_worker` or `gauzy_callback`.
///
/// Names match `[a-z][a-z0-9_]{0,31}` and never contain [`NAME_SEPARATOR`], which is what makes
/// `<domain>:<member>` a unique name for one pair.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Domain(String);

impl Domain {
    /// Validates a domain name. Rejection is [`LockError::InvalidDomain`].
    pub fn new(name: &str) -> Result<Self, LockError> {
        let bytes = name.as_bytes();
        if bytes.is_empty()
            || bytes.len() > MAX_DOMAIN_BYTES
            || !bytes.first().is_some_and(|byte| byte.is_ascii_lowercase())
            || !bytes[1..]
                .iter()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'_')
        {
            return Err(LockError::InvalidDomain);
        }
        Ok(Self(name.to_owned()))
    }

    /// The registered name, also the first part of the hashed lock name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.0
    }
}

/// One member of a domain: one scoped table, one worker job occurrence, one idempotency scope.
///
/// Names are 1 to [`MAX_MEMBER_BYTES`] UTF-8 bytes with no control character and no surrounding
/// whitespace, so the hashed name is the same string an operator can search for in `pg_locks`.
/// A member may contain [`NAME_SEPARATOR`] — for example the RFC 3339 label of a job occurrence —
/// because a domain never can, which keeps `<domain>:<member>` a unique name for one pair.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Member(String);

impl Member {
    /// Validates a member name. Rejection is [`LockError::InvalidMember`].
    pub fn new(name: &str) -> Result<Self, LockError> {
        let bytes = name.as_bytes();
        if bytes.is_empty()
            || bytes.len() > MAX_MEMBER_BYTES
            || name.chars().any(char::is_control)
            || name.chars().next().is_some_and(char::is_whitespace)
            || name.chars().next_back().is_some_and(char::is_whitespace)
        {
            return Err(LockError::InvalidMember);
        }
        Ok(Self(name.to_owned()))
    }

    /// The registered member name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.0
    }
}

/// The exact name PostgreSQL is asked to hash for this member.
#[must_use]
pub fn lock_name(domain: &Domain, member: &Member) -> String {
    let mut name = String::with_capacity(domain.name().len() + 1 + member.name().len());
    name.push_str(domain.name());
    name.push(NAME_SEPARATOR);
    name.push_str(member.name());
    name
}

/// The 64-bit advisory key for one member, identical to what the database computes for
/// `SELECT hashtextextended('<domain>:<member>', <seed>)`.
///
/// This is the derivation the draft recommends for named resources: a table name, a job
/// occurrence, a release step. Rust and NestJS agree byte for byte, and an operator can prove any
/// key by running the SQL.
#[must_use]
pub fn derive_key(domain: &Domain, member: &Member, seed: Seed) -> LockKey {
    LockKey::from_big_int(hashtext_extended(&lock_name(domain, member), seed))
}

/// The two-32-bit form of the same name, in the pair key space.
///
/// PostgreSQL keeps the two spaces apart, so this is a second lock next to [`derive_key`], not a
/// spelling of it. Use it only for a resource that genuinely needs two independent 32-bit
/// coordinates, such as a composite key that must stay readable in `pg_locks`.
#[must_use]
pub fn derive_pair_key(domain: &Domain, member: &Member, seed: Seed) -> LockKey {
    let hashed = hashtext_extended(&lock_name(domain, member), seed);
    LockKey::from_pair((hashed >> 32) as i32, hashed as i32)
}

/// The 64-bit key for a request fingerprint already computed by `ever-idempotency`.
///
/// The fingerprint is a SHA-256 digest, so its first eight bytes are used directly instead of
/// hashing the name again. This keys a duplicate callback or a replayed request onto one advisory
/// lock, which is the locking the idempotency contract deliberately leaves to the host
/// (`spec/idempotency/README.md:5`: "The policy does no locking").
///
/// The key is in the bigint space but was not derived with `hashtextextended`. Register it
/// through [`LockRegistry`] so a later name-derived key that lands on the same number is refused
/// as a collision instead of silently sharing a lock.
pub fn derive_fingerprint_key(fingerprint_hex: &str) -> Result<LockKey, LockError> {
    if fingerprint_hex.len() != 64
        || !fingerprint_hex
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err(LockError::InvalidFingerprint);
    }
    let mut head = [0_u8; 8];
    for (index, slot) in head.iter_mut().enumerate() {
        let high = hex_value(fingerprint_hex.as_bytes()[index * 2])?;
        let low = hex_value(fingerprint_hex.as_bytes()[index * 2 + 1])?;
        *slot = (high << 4) | low;
    }
    Ok(LockKey::from_big_int(i64::from_be_bytes(head)))
}

fn hex_value(byte: u8) -> Result<u8, LockError> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        _ => Err(LockError::InvalidFingerprint),
    }
}

/// SQL that lets PostgreSQL derive the same key, for a cross-runtime check in a conformance run.
#[must_use]
pub fn pg_key_sql(domain: &Domain, member: &Member, seed: Seed) -> String {
    let escaped = lock_name(domain, member).replace('\'', "''");
    format!("SELECT hashtextextended('{escaped}', {});", seed.get())
}

/// Which tenant scope a lock belongs to.
///
/// ADR-001 (`adr/001-tenancy.md:11`) puts scope "in updates, deletes, locks and conflict keys" and
/// states "A missing organization never means all organizations". The same ADR measures
/// (`adr/001-tenancy.md:13-27`) that Gauzy declares its scope column nullable on 233 core entity
/// classes, that 0 of 444 migration files ever tightened it, and that 287 `IsNull()` call sites
/// read the null on purpose. A guard that assumed a non-null scope is therefore not enforceable on
/// today's schema, so the null case is a named value here rather than an absent one, and an absent
/// organization never renders as a wildcard.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Scope {
    /// The declared "belongs to no organization" case.
    Global,
    /// One tenant, optionally pinned to one organization.
    Tenant {
        /// The tenant id as the product stores it.
        tenant: String,
        /// `None` means the scope is the tenant alone, never every organization.
        organization: Option<String>,
    },
}

/// Longest tenant or organization id accepted in a lock name.
pub const MAX_SCOPE_ID_BYTES: usize = 128;

impl Scope {
    /// Builds a tenant scope, validating both ids. Rejection is [`LockError::InvalidMember`].
    pub fn tenant(tenant: &str, organization: Option<&str>) -> Result<Self, LockError> {
        validate_scope_id(tenant)?;
        if let Some(organization) = organization {
            validate_scope_id(organization)?;
        }
        Ok(Self::Tenant {
            tenant: tenant.to_owned(),
            organization: organization.map(str::to_owned),
        })
    }

    /// The lock-name fragment for this scope.
    ///
    /// `global` is spelled out so a global lock is visible as a global lock, and a tenant without
    /// an organization keeps the tenant part alone.
    #[must_use]
    pub fn render(&self) -> String {
        match self {
            Self::Global => "global".to_owned(),
            Self::Tenant {
                tenant,
                organization: None,
            } => format!("tenant={tenant}"),
            Self::Tenant {
                tenant,
                organization: Some(organization),
            } => format!("tenant={tenant},organization={organization}"),
        }
    }

    /// A member name that binds a resource to this scope, such as a table row set.
    pub fn member(&self, resource: &str) -> Result<Member, LockError> {
        Member::new(&format!("{resource}#{}", self.render()))
    }
}

fn validate_scope_id(value: &str) -> Result<(), LockError> {
    let bytes = value.as_bytes();
    if bytes.is_empty()
        || bytes.len() > MAX_SCOPE_ID_BYTES
        || value.contains(['=', ',', '#', NAME_SEPARATOR])
        || value.chars().any(char::is_control)
    {
        return Err(LockError::InvalidMember);
    }
    Ok(())
}

/// A fencing token for one lock resource.
///
/// A fence is handed out with the lock and is the only proof a holder has that it is still the
/// holder. It increases by exactly one for each new acquisition of the same resource and never
/// wraps: reaching [`MAX_FENCE`] is an error, not a reset to zero, because a wrapped token would
/// make an old holder look current.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Fence(u64);

impl Fence {
    /// The first token issued for a resource.
    pub const GENESIS: Self = Self(1);

    /// Validates a token read from storage. `0` and anything above [`MAX_FENCE`] are rejected.
    pub const fn new(value: u64) -> Result<Self, LockError> {
        if value == 0 || value > MAX_FENCE {
            return Err(LockError::FenceInvalid);
        }
        Ok(Self(value))
    }

    /// The value stored in the `bigint` column.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    /// The token for the next acquisition of the same resource.
    pub const fn advance(self) -> Result<Self, LockError> {
        if self.0 >= MAX_FENCE {
            return Err(LockError::FenceExhausted);
        }
        Ok(Self(self.0 + 1))
    }

    /// The token a fresh resource starts from, or the successor of the token just read.
    pub fn next_after(current: Option<Self>) -> Result<Self, LockError> {
        match current {
            None => Ok(Self::GENESIS),
            Some(previous) => previous.advance(),
        }
    }

    /// A holder may write only with the token that equals the current one.
    #[must_use]
    pub const fn admits(self, current: Self) -> bool {
        self.0 == current.0
    }

    /// True when another acquisition has already moved past this token.
    #[must_use]
    pub const fn is_stale(self, current: Self) -> bool {
        self.0 < current.0
    }

    /// The same number as a row revision, so a fenced write can also carry the
    /// `ever-concurrency` predicate. `None` is unreachable while [`MAX_FENCE`] is respected.
    #[must_use]
    pub fn as_version(self) -> Option<Version> {
        Version::new(self.0).ok()
    }
}
