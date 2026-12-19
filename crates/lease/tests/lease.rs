// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

//! Conformance for the lease and its fencing token.
//!
//! Every expected value below is quoted from a published requirement or a published PostgreSQL
//! statement, never computed by the crate under test:
//! - `workspace/projects/ever-shop/13-conformance.md:55` (J08): "Order and outbox committed, capture
//!   pending, old lease expires | Resume with a new lease. Replay the stale completion and verify
//!   fencing."
//! - `workspace/projects/ever-shop/13-conformance.md:33` (Q11): "Replay duplicated and reordered
//!   events under old and new worker leases. … Exactly one worker commits each effect."
//! - `workspace/projects/ever-shop/11-demand-architecture.md:118`: "A leased worker uses a fencing
//!   token, so a late worker cannot overwrite its successor."
//! - `workspace/projects/ever-primitives/build/adr/007-shared-schema.md:9`: the qualification run must
//!   cover "a held worker lease", and `:5`: "Hosts cannot run competing writers for the same
//!   operation."
//! - `workspace/projects/ever-primitives/build/adr/008-rust-modules.md:15`: "They cannot both own the
//!   same write or background job."
//! - `spec/concurrency/README.md:3`: "Revisions are positive integers through 9007199254740991."
//! - PostgreSQL `pg_try_advisory_lock(key bigint) → boolean`: "will either obtain the lock immediately
//!   and return true, or return false without waiting if the lock cannot be acquired immediately."
//! - `crates/errors/src/lib.rs:86-91` (the shared error contract): "error details must contain only
//!   finite numbers", and `is_valid_code` is the published code validator.

use ever_advisory_lock::{
    Domain, DomainRegistry, Fence, KeySpace, LockKey, MAX_FENCE, Member, load_registry,
};
use ever_concurrency::MAX_VERSION;
use ever_errors::{DomainError, ErrorDetail, is_valid_code};
use ever_lease::{
    HoldFailure, HolderId, HolderProof, Lease, LeaseDenial, LeaseError, LeaseHost, LeaseProof,
    LeaseSession, MIN_LEASE_MS, RenewOutcome, hold_lease, next_occurrence, occurrence_key,
    try_take,
};
use ever_schedule::{Cron, Schedule};
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

type Failure = Box<dyn std::error::Error>;

/// The published registry, read from the file it is owned in rather than restated here.
fn registry() -> DomainRegistry {
    let text = include_str!("../../../spec/advisory-lock/registry.json");
    load_registry(text).unwrap_or_else(|error| panic!("{error}"))
}

fn key() -> LockKey {
    registry()
        .key_for(
            &Domain::new("demand_worker").unwrap_or_else(|error| panic!("{error}")),
            &Member::new("outbox").unwrap_or_else(|error| panic!("{error}")),
        )
        .unwrap_or_else(|error| panic!("{error}"))
}

fn worker(name: &str) -> HolderId {
    HolderId::new(name).unwrap_or_else(|error| panic!("{error}"))
}

fn lease(holder: &str, fence: u64, expires_at_ms: i64) -> Lease {
    Lease::new(
        key(),
        worker(holder),
        Fence::new(fence).unwrap_or_else(|error| panic!("{error}")),
        expires_at_ms,
    )
    .unwrap_or_else(|error| panic!("{error}"))
}

/// Runs a future that never blocks, which is all a state-machine host produces.
fn block_on<F: Future>(future: F) -> F::Output {
    let waker = Waker::noop();
    let mut cx = Context::from_waker(waker);
    let mut future = pin!(future);
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
    }
}

#[test]
fn a_holder_can_prove_the_lease_it_was_given() -> Result<(), Failure> {
    // J08: a completion that arrives while the term is open is the holder's own work.
    let holder = worker("worker-7");
    let record = lease("worker-7", 1, 9_000);
    let proof = HolderProof {
        record: &record,
        token: Fence::GENESIS,
        holder: &holder,
        now_ms: 5_000,
    }
    .evaluate();
    assert_eq!(
        proof,
        LeaseProof::Valid {
            fence: Fence::GENESIS,
            expires_at_ms: 9_000,
        }
    );
    Ok(())
}

#[test]
fn a_stale_completion_is_refused_and_names_the_current_holder() -> Result<(), Failure> {
    // J08 "Replay the stale completion and verify fencing"; 11-demand-architecture.md:118 "a late
    // worker cannot overwrite its successor".
    let holder = worker("worker-7");
    let current = lease("worker-9", 2, 20_000);
    let proof = HolderProof {
        record: &current,
        token: Fence::GENESIS,
        holder: &holder,
        now_ms: 12_000,
    }
    .evaluate();
    assert_eq!(
        proof,
        LeaseProof::Superseded {
            current_fence: Fence::new(2)?,
            current_holder: worker("worker-9"),
        }
    );
    assert!(!proof.is_valid());
    let denial = proof.try_admit().err();
    let denial = denial.unwrap_or_else(|| panic!("a superseded lease must be refused"));
    let error = DomainError::try_from(denial.clone())?;
    assert!(is_valid_code(error.code()));
    assert_eq!(
        denial.to_string(),
        "lease superseded by worker-9 at fence 2"
    );
    Ok(())
}

#[test]
fn an_expired_lease_is_refused_for_the_worker_that_let_it_lapse() -> Result<(), Failure> {
    let holder = worker("worker-7");
    let record = lease("worker-7", 1, 9_000);
    let proof = HolderProof {
        record: &record,
        token: Fence::new(1)?,
        holder: &holder,
        now_ms: 9_000,
    }
    .evaluate();
    assert_eq!(
        proof,
        LeaseProof::Expired {
            expires_at_ms: 9_000,
            now_ms: 9_000,
        }
    );
    Ok(())
}

#[test]
fn a_worker_that_is_not_the_row_owner_cannot_write() -> Result<(), Failure> {
    let record = lease("worker-7", 1, 9_000);
    let proof = HolderProof {
        record: &record,
        token: Fence::GENESIS,
        holder: &worker("worker-8"),
        now_ms: 5_000,
    }
    .evaluate();
    assert_eq!(
        proof,
        LeaseProof::WrongHolder {
            record_holder: worker("worker-7"),
        }
    );
    Ok(())
}

#[test]
fn a_lapsed_lease_is_taken_at_the_next_fence() -> Result<(), Failure> {
    // J08 "Resume with a new lease": the new holder's fence is above the expired one, so every
    // write that still carries the old token is refused.
    let expired = lease("worker-7", 1, 9_000);
    let outcome = try_take(ever_lease::Take {
        key: key(),
        holder: &worker("worker-9"),
        current: Some(&expired),
        now_ms: 12_000,
        term_ms: 3_000,
        lock_granted: true,
    })?;
    match outcome {
        ever_lease::TakeOutcome::Granted(lease) => {
            assert_eq!(lease.holder(), &worker("worker-9"));
            assert_eq!(lease.fence().get(), 2, "one above the fence just read");
            assert_eq!(lease.expires_at_ms(), 15_000);
        }
        other => panic!("a lapsed lease must be granted, got {other:?}"),
    }
    Ok(())
}

#[test]
fn a_live_lease_of_another_worker_is_reported_with_its_expiry() -> Result<(), Failure> {
    // ADR-007:5 "Hosts cannot run competing writers for the same operation."
    let live = lease("worker-7", 1, 20_000);
    let outcome = try_take(ever_lease::Take {
        key: key(),
        holder: &worker("worker-9"),
        current: Some(&live),
        now_ms: 12_000,
        term_ms: 3_000,
        lock_granted: true,
    })?;
    assert_eq!(
        outcome,
        ever_lease::TakeOutcome::Held {
            holder: worker("worker-7"),
            fence: Fence::GENESIS,
            expires_at_ms: 20_000,
        }
    );
    Ok(())
}

#[test]
fn a_busy_advisory_lock_changes_nothing() -> Result<(), Failure> {
    // `pg_try_advisory_lock` "return false without waiting if the lock cannot be acquired
    // immediately": the worker read nothing, so it must write nothing.
    let outcome = try_take(ever_lease::Take {
        key: key(),
        holder: &worker("worker-9"),
        current: None,
        now_ms: 12_000,
        term_ms: 3_000,
        lock_granted: false,
    })?;
    assert_eq!(outcome, ever_lease::TakeOutcome::Busy);
    Ok(())
}

#[test]
fn every_grant_raises_the_fence_by_exactly_one() -> Result<(), Failure> {
    let mut current: Option<Lease> = None;
    let mut fences = Vec::new();
    for round in 0..3 {
        let now_ms = 1_000 + round * 10_000;
        let outcome = try_take(ever_lease::Take {
            key: key(),
            holder: &worker(&format!("worker-{}", round)),
            current: current.as_ref(),
            now_ms,
            term_ms: 3_000,
            lock_granted: true,
        })?;
        match outcome {
            ever_lease::TakeOutcome::Granted(lease) => {
                fences.push(lease.fence().get());
                current = Some(lease);
            }
            other => panic!("round {round} must be granted, got {other:?}"),
        }
    }
    assert_eq!(fences, vec![1, 2, 3]);
    Ok(())
}

#[test]
fn renewal_keeps_the_same_fence() -> Result<(), Failure> {
    let holder = worker("worker-7");
    let record = lease("worker-7", 4, 9_000);
    match ever_lease::renew(&record, &holder, Fence::new(4)?, 8_000, 5_000) {
        RenewOutcome::Extended(lease) => {
            assert_eq!(lease.fence().get(), 4, "a renewal must not move the fence");
            assert_eq!(lease.expires_at_ms(), 13_000);
        }
        other => panic!("a live lease must renew, got {other:?}"),
    }
    assert_eq!(
        ever_lease::renew(&record, &holder, Fence::new(4)?, 8_000, 999),
        RenewOutcome::InvalidTerm,
        "a term below the supported range is refused"
    );
    assert_eq!(MIN_LEASE_MS, 1_000);
    Ok(())
}

#[test]
fn renewal_cannot_rescue_a_worker_whose_term_lapsed() -> Result<(), Failure> {
    let holder = worker("worker-7");
    let record = lease("worker-7", 4, 9_000);
    match ever_lease::renew(&record, &holder, Fence::new(4)?, 9_500, 5_000) {
        RenewOutcome::Denied(LeaseProof::Expired {
            expires_at_ms,
            now_ms,
        }) => {
            assert_eq!(expires_at_ms, 9_000);
            assert_eq!(now_ms, 9_500);
        }
        other => panic!("a lapsed lease must be refused, got {other:?}"),
    }
    Ok(())
}

#[test]
fn the_fence_stops_at_the_published_safe_integer_bound() -> Result<(), Failure> {
    // spec/concurrency/README.md:3 "Revisions are positive integers through 9007199254740991."
    assert_eq!(MAX_FENCE, MAX_VERSION);
    assert_eq!(MAX_FENCE, 9_007_199_254_740_991);
    let last = Fence::new(MAX_FENCE)?;
    assert_eq!(
        last.advance().err(),
        Some(ever_advisory_lock::LockError::FenceExhausted)
    );
    let at_the_top = lease("worker-7", MAX_FENCE, 9_000);
    let error = try_take(ever_lease::Take {
        key: key(),
        holder: &worker("worker-9"),
        current: Some(&at_the_top),
        now_ms: 12_000,
        term_ms: 3_000,
        lock_granted: true,
    })
    .err();
    assert_eq!(error, Some(LeaseError::InvalidFence));
    Ok(())
}

#[test]
fn a_denial_carries_a_valid_code_and_only_finite_numbers() -> Result<(), Failure> {
    // crates/errors/src/lib.rs:86-91: details must hold only finite numbers; `is_valid_code` is the
    // published shape check for a code.
    let holder = worker("worker-7");
    let record = lease("worker-7", 1, 9_000);
    let proof = HolderProof {
        record: &record,
        token: Fence::GENESIS,
        holder: &holder,
        now_ms: 9_500,
    }
    .evaluate();
    let denial: LeaseDenial = proof
        .try_admit()
        .err()
        .unwrap_or_else(|| panic!("expected a denial"));
    let error = DomainError::try_from(denial)?;
    assert!(is_valid_code(error.code()));
    assert_eq!(error.code(), "LEASE_EXPIRED");
    let mut seen = 0;
    for value in error.details().values() {
        if let ErrorDetail::Number(number) = value {
            assert!(
                number.is_finite(),
                "an error detail must be a finite number"
            );
            seen += 1;
        }
    }
    assert_eq!(
        seen, 2,
        "the expiry and the check instant are both reported"
    );
    Ok(())
}

#[test]
fn one_job_slot_is_one_lock_key() -> Result<(), Failure> {
    // spec/schedule/README.md:13 "Use the same database release for every preview, dispatcher and
    // worker", and ADR-008:15 "They cannot both own the same write or background job": two workers
    // racing on the same slot must derive the same key, and a later slot must derive a different one.
    let cron: Cron = "0 6 * * *".parse()?;
    let schedule = Schedule::new("2026-12-18T05:00:00Z".parse()?);
    let slot =
        next_occurrence(&schedule, &cron).unwrap_or_else(|| panic!("a daily cron has a next slot"));
    assert!(
        slot.label.starts_with("2026-12-18T06:00"),
        "the 06:00 slot is the one labeled, got {}",
        slot.label
    );
    let job = Domain::new("demand_worker")?;
    let published = registry();
    let first = occurrence_key(&job, &slot, &published)?;
    let again = occurrence_key(&job, &slot, &published)?;
    assert_eq!(first, again, "one slot must be one resource");
    assert_eq!(first.space(), KeySpace::BigInt);
    let next_schedule = Schedule::new(slot.at);
    let next_slot = next_occurrence(&next_schedule, &cron).unwrap_or_else(|| panic!("next slot"));
    let next_key = occurrence_key(&job, &next_slot, &published)?;
    assert_ne!(first, next_key, "a different slot is a different resource");
    assert_ne!(slot.label, next_slot.label);

    // L-1 in LEAD-DECISIONS.md: the seed is the registry's, never the caller's, so a job nobody
    // allocated cannot be leased at all — there is no seed to get wrong.
    let outsider = Domain::new("unallocated_worker")?;
    assert_eq!(
        occurrence_key(&outsider, &slot, &published).err(),
        Some(LeaseError::UnregisteredJob),
        "an unregistered job has no key to race on"
    );
    assert_eq!(
        LeaseError::UnregisteredJob.code(),
        "LEASE_JOB_UNREGISTERED",
        "and the refusal carries a stable code"
    );
    assert!(is_valid_code(LeaseError::UnregisteredJob.code()));
    Ok(())
}

#[derive(Clone, Debug, Default)]
struct Store {
    current: Option<Lease>,
    granted: bool,
    claims: usize,
}

struct FakeSession<'a> {
    store: &'a mut Store,
}

struct FakeHost {
    store: Store,
}

impl LeaseHost for FakeHost {
    type Session<'a> = FakeSession<'a>;

    async fn acquire(&mut self, _key: LockKey) -> Result<(Self::Session<'_>, bool), LeaseError> {
        let granted = self.store.granted;
        Ok((
            FakeSession {
                store: &mut self.store,
            },
            granted,
        ))
    }
}

impl LeaseSession for FakeSession<'_> {
    async fn current(&mut self) -> Result<Option<Lease>, LeaseError> {
        Ok(self.store.current.clone())
    }

    async fn claim(&mut self, lease: &Lease) -> Result<(), LeaseError> {
        self.store.current = Some(lease.clone());
        self.store.claims += 1;
        Ok(())
    }

    async fn release(&mut self, holder: &HolderId, token: Fence) -> Result<(), LeaseError> {
        let holds = self
            .store
            .current
            .as_ref()
            .is_some_and(|current| current.holder() == holder && current.fence() == token);
        if holds {
            self.store.current = None;
        }
        Ok(())
    }
}

#[test]
fn one_worker_holds_the_lease_and_the_next_one_waits() -> Result<(), Failure> {
    let mut host = FakeHost {
        store: Store {
            current: None,
            granted: true,
            claims: 0,
        },
    };
    let first = block_on(hold_lease(
        &mut host,
        key(),
        &worker("worker-7"),
        5_000,
        10_000,
    ))?;
    assert_eq!(first.fence().get(), 1);
    assert_eq!(host.store.claims, 1);

    // Q11 "Exactly one worker commits each effect": the second worker is told who holds it.
    let busy = block_on(hold_lease(
        &mut host,
        key(),
        &worker("worker-9"),
        6_000,
        3_000,
    ))
    .err();
    match busy {
        Some(HoldFailure::Held {
            holder,
            expires_at_ms,
            ..
        }) => {
            assert_eq!(holder, worker("worker-7"));
            assert_eq!(expires_at_ms, 15_000);
        }
        other => panic!("a live lease must be reported as held, got {other:?}"),
    }
    assert_eq!(host.store.claims, 1, "a waiting worker writes nothing");

    // The advisory lock is busy for a third worker: nothing is read and nothing is written.
    host.store.granted = false;
    let busy = block_on(hold_lease(
        &mut host,
        key(),
        &worker("worker-10"),
        7_000,
        3_000,
    ))
    .err();
    assert_eq!(busy, Some(HoldFailure::Busy));
    host.store.granted = true;

    // After the term lapses the next worker resumes at a higher fence (J08).
    let resumed = block_on(hold_lease(
        &mut host,
        key(),
        &worker("worker-9"),
        20_000,
        3_000,
    ))?;
    assert_eq!(resumed.fence().get(), 2);
    assert_eq!(host.store.claims, 2);
    Ok(())
}

#[test]
fn a_holder_that_loses_the_lease_cannot_write_after_the_resume() -> Result<(), Failure> {
    let mut host = FakeHost {
        store: Store {
            current: None,
            granted: true,
            claims: 0,
        },
    };
    let slow = block_on(hold_lease(
        &mut host,
        key(),
        &worker("worker-7"),
        5_000,
        1_000,
    ))?;
    let _fast = block_on(hold_lease(
        &mut host,
        key(),
        &worker("worker-9"),
        8_000,
        5_000,
    ));
    let current = host
        .store
        .current
        .clone()
        .unwrap_or_else(|| panic!("a lease must exist"));
    let proof = HolderProof {
        record: &current,
        token: slow.fence(),
        holder: &worker("worker-7"),
        now_ms: 9_000,
    }
    .evaluate();
    assert_eq!(
        proof,
        LeaseProof::Superseded {
            current_fence: Fence::new(2)?,
            current_holder: worker("worker-9"),
        },
        "the slow worker's completion must be refused"
    );
    Ok(())
}
