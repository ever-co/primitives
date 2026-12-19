// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

//! Conformance against published PostgreSQL semantics only.
//!
//! Every expected value here comes from one of these published statements, quoted in the test:
//! - PostgreSQL 19 §9.29.10: "identified either by a single 64-bit key value or two 32-bit key
//!   values (note that these two key spaces do not overlap)"; "Multiple session-level lock requests
//!   stack, so that if the same resource identifier is locked three times there must then be three
//!   unlock requests to release the resource in advance of session end"; `pg_advisory_unlock`
//!   "Returns true if the lock is successfully released. If the lock was not held, false is
//!   returned"; "If a session already holds a given advisory lock, additional requests by it will
//!   always succeed, even if other sessions are awaiting the lock"; transaction-level locks "are
//!   automatically released at the end of the transaction, and there is no explicit unlock
//!   operation".
//! - PostgreSQL 19 §13.3.5: a session-level lock "will still be held following the rollback".
//! - `pg_try_advisory_lock(key bigint) → boolean`: "obtain the lock immediately and return true,
//!   or return false without waiting if the lock cannot be acquired immediately".
//! - PostgreSQL's released C: `hashtextextended` in `src/backend/access/hash/hashfunc.c` calls
//!   `hash_any_extended(VARDATA_ANY(key), VARSIZE_ANY_EXHDR(key), PG_GETARG_INT64(1))` and returns
//!   it as `int8`; `hash_bytes_extended` in `src/backend/common/hash/hashfn.c` sets
//!   `a = b = c = 0x9e3779b9 + len + 3923095`, perturbs it with the seed only when the seed is
//!   non-zero, and returns `((uint64) b << 32) | c`.
//!
//! The oracle below is a separate transliteration of that C, written against the published source
//! rather than against the crate under test.

use ever_advisory_lock::{
    KeySpace, LockKey, LockScope, ReleaseOutcome, Seed, SessionLocks, hash_bytes_extended,
    hashtext_extended,
};
#[path = "common/oracle.rs"]
mod oracle;

fn names() -> Vec<Vec<u8>> {
    let mut list: Vec<Vec<u8>> = vec![vec![], b"a".to_vec(), b"release:demand_stock".to_vec()];
    for length in 0..=40 {
        list.push((0..length).map(|byte| (byte % 253) as u8 + 1).collect());
    }
    for word in 0..4_u32 {
        list.push(
            (0..(word * 12 + 5))
                .map(|byte| (byte % 17) as u8 + 1)
                .collect(),
        );
    }
    list.push("release:gauzy_migration_ledger".as_bytes().to_vec());
    list.push("demand_worker:2026-12-18T06:00:00Z".as_bytes().to_vec());
    list.push("teams_timer:tenant-3/project-9".as_bytes().to_vec());
    list
}

fn seeds() -> Vec<u64> {
    vec![
        0,
        1,
        2,
        0xFFFF_FFFF,
        0x1_0000_0000,
        u64::from(u32::MAX) + 7,
        u64::MAX,
    ]
}

#[test]
fn pg_derivation_matches_the_published_algorithm() {
    for name in names() {
        for seed in seeds() {
            assert_eq!(
                hash_bytes_extended(&name, seed),
                oracle::oracle_hash(&name, seed),
                "hash_bytes_extended differs for {} bytes and seed {seed}",
                name.len(),
            );
        }
    }
}

#[test]
fn every_byte_of_the_name_and_the_seed_changes_the_key() {
    // The published algorithm mixes `len` into the initial state and mixes the seed when it is
    // non-zero, so an empty name and a one-byte name cannot agree, and a seed of zero is the
    // documented "no perturbation" case.
    assert_ne!(
        hash_bytes_extended(b"", 0),
        hash_bytes_extended(b"a", 0),
        "length must enter the hash"
    );
    assert_eq!(
        hash_bytes_extended(b"release:x", 0),
        hash_bytes_extended(b"release:x", Seed::ZERO.get()),
        "Seed::ZERO must be the unseeded case PostgreSQL documents"
    );
    assert_ne!(
        hash_bytes_extended(b"release:x", 1),
        hash_bytes_extended(b"release:x", 2),
        "a non-zero seed must perturb the state"
    );
    assert_ne!(
        hash_bytes_extended(b"release:x", 1),
        hash_bytes_extended(b"release:y", 1),
        "every byte must reach the result"
    );
}

#[test]
fn hash_keys_span_the_signed_bigint_range() {
    // `hashtextextended` returns the unsigned result as `int8`, so a high bit means a negative
    // advisory key. PostgreSQL accepts any bigint, so the guard must not assume positivity.
    let mut negatives = 0;
    let mut positives = 0;
    for name in names() {
        let key = hashtext_extended(&String::from_utf8_lossy(&name), Seed::new(7));
        if key < 0 {
            negatives += 1;
        } else {
            positives += 1;
        }
        assert_eq!(
            LockKey::from_big_int(key).bigint(),
            Some(key),
            "the bigint form must round-trip the signed key"
        );
    }
    assert!(negatives > 0, "expected keys with the high bit set");
    assert!(positives > 0, "expected keys below the high bit");
}

#[test]
fn the_two_key_spaces_do_not_overlap() {
    // §9.29.10: "these two key spaces do not overlap", so 42 as a bigint and (0, 42) as a pair
    // are two resources and both may be taken by the same session at the same time.
    let big = LockKey::from_big_int(42);
    let pair = LockKey::from_pair(0, 42);
    assert_ne!(big, pair);
    assert_eq!(big.space(), KeySpace::BigInt);
    assert_eq!(pair.space(), KeySpace::Pair);
    assert_eq!(pair.pair(), Some((0, 42)));
    assert_eq!(pair.bigint(), None);
    assert_eq!(big.bigint(), Some(42));
    assert_eq!(big.pair(), None);

    let mut held = SessionLocks::new();
    assert!(matches!(
        held.acquire(big, LockScope::Session, true),
        ever_advisory_lock::AcquireOutcome::Granted { depth: 1, .. }
    ));
    assert!(matches!(
        held.acquire(pair, LockScope::Session, true),
        ever_advisory_lock::AcquireOutcome::Granted { depth: 1, .. }
    ));
    assert!(held.holds(big) && held.holds(pair));

    // The published SQL forms differ per space, and the guard emits the one for its own space.
    assert_eq!(big.try_acquire_sql(), "SELECT pg_try_advisory_lock(42);");
    assert_eq!(
        pair.try_acquire_sql(),
        "SELECT pg_try_advisory_lock(0, 42);"
    );
    assert_eq!(big.release_sql(), "SELECT pg_advisory_unlock(42);");
    assert_eq!(pair.release_sql(), "SELECT pg_advisory_unlock(0, 42);");
}

#[test]
fn session_level_requests_stack_and_need_matching_releases() {
    // "if the same resource identifier is locked three times there must then be three unlock
    // requests to release the resource in advance of session end".
    let key = LockKey::from_big_int(-123_456_789_012);
    let mut held = SessionLocks::new();
    for depth in 1..=3 {
        let outcome = held.acquire(key, LockScope::Session, true);
        assert!(
            matches!(outcome, ever_advisory_lock::AcquireOutcome::Granted { depth: got, reentrant } if got == depth && reentrant == (depth > 1)),
            "request {depth} must stack and report its depth"
        );
    }
    assert_eq!(held.depth(key, LockScope::Session), 3);
    for remaining in [2, 1, 0] {
        assert_eq!(
            held.release(key, LockScope::Session),
            ReleaseOutcome::Released { depth: remaining },
        );
    }
    assert!(!held.holds(key));
}

/// Takes a lock the session does not hold yet, and asserts the answer PostgreSQL gives for a free
/// resource: granted, one request deep, and not reentrant.
fn grant(held: &mut SessionLocks, key: LockKey, scope: ever_advisory_lock::LockScope) {
    assert_eq!(
        held.acquire(key, scope, true),
        ever_advisory_lock::AcquireOutcome::Granted {
            depth: 1,
            reentrant: false
        },
        "a free resource must be granted on the first request"
    );
}

#[test]
fn unlocking_a_lock_this_session_never_took_reports_not_held() {
    // `pg_advisory_unlock` "Returns true if the lock is successfully released. If the lock was not
    // held, false is returned, and in addition, an SQL warning will be reported by the server."
    let key = LockKey::from_big_int(7);
    let mut held = SessionLocks::new();
    assert_eq!(
        held.release(key, LockScope::Session),
        ReleaseOutcome::NotHeld
    );
    assert_eq!(held.release_all(), 0);
}

#[test]
fn a_session_that_holds_the_lock_is_granted_even_while_another_waits() {
    // "If a session already holds a given advisory lock, additional requests by it will always
    // succeed, even if other sessions are awaiting the lock."
    let key = LockKey::from_pair(11, 22);
    let mut held = SessionLocks::new();
    assert_eq!(
        held.acquire(key, LockScope::Session, true),
        ever_advisory_lock::AcquireOutcome::Granted {
            depth: 1,
            reentrant: false
        },
    );
    assert_eq!(
        held.acquire(key, LockScope::Session, false),
        ever_advisory_lock::AcquireOutcome::Granted {
            depth: 2,
            reentrant: true
        },
        "a held resource must be granted to its own session, which has already asked for it"
    );
    // `pg_locks` lists an advisory lock with a `lockcontext` of `session` or `transaction`, so the
    // transaction-level request is a different lock and is not covered by the session lock this
    // session already holds: it is answered by `pg_try_advisory_lock`, which said false.
    assert_eq!(
        held.acquire(key, LockScope::Transaction, false),
        ever_advisory_lock::AcquireOutcome::Busy,
        "the two lock contexts are different resources"
    );
}

#[test]
fn a_busy_lock_is_reported_without_waiting() {
    // `pg_try_advisory_lock` "will either obtain the lock immediately and return true, or return
    // false without waiting if the lock cannot be acquired immediately."
    let key = LockKey::from_big_int(99);
    let mut held = SessionLocks::new();
    assert_eq!(
        held.acquire(key, LockScope::Transaction, false),
        ever_advisory_lock::AcquireOutcome::Busy,
    );
    assert_eq!(held.depth(key, LockScope::Transaction), 0);
}

#[test]
fn transaction_end_releases_transaction_locks_and_leaves_session_locks() {
    // Transaction-level locks "are automatically released at the end of the transaction"; a
    // session-level lock "will still be held following the rollback".
    let session_key = LockKey::from_big_int(1);
    let transaction_key = LockKey::from_big_int(2);
    let mut held = SessionLocks::new();
    grant(&mut held, session_key, LockScope::Session);
    grant(&mut held, transaction_key, LockScope::Transaction);
    assert_eq!(held.end_transaction(), 1);
    assert!(held.holds(session_key));
    assert!(!held.holds(transaction_key));

    let mut aborted = SessionLocks::new();
    grant(&mut aborted, session_key, LockScope::Session);
    grant(&mut aborted, transaction_key, LockScope::Transaction);
    assert_eq!(aborted.abort_transaction(), 1);
    assert_eq!(aborted.depth(session_key, LockScope::Session), 1);

    // A session-level lock taken inside a rolled-back transaction survives it.
    let mut survivor = SessionLocks::new();
    grant(&mut survivor, session_key, LockScope::Session);
    assert_eq!(survivor.abort_transaction(), 0);
    assert_eq!(survivor.depth(session_key, LockScope::Session), 1);
}

#[test]
fn transaction_level_locks_have_no_manual_release() {
    // "there is no explicit unlock operation" for transaction-level requests.
    let key = LockKey::from_big_int(3);
    let mut held = SessionLocks::new();
    grant(&mut held, key, LockScope::Transaction);
    assert_eq!(
        held.release(key, LockScope::Transaction),
        ReleaseOutcome::NoManualRelease,
    );
    assert_eq!(held.depth(key, LockScope::Transaction), 1);
}

#[test]
fn unlock_all_clears_session_locks_only() {
    // `pg_advisory_unlock_all` "Releases all session-level advisory locks held by the current
    // session."
    let mut held = SessionLocks::new();
    grant(&mut held, LockKey::from_big_int(10), LockScope::Session);
    grant(&mut held, LockKey::from_big_int(11), LockScope::Session);
    grant(&mut held, LockKey::from_big_int(12), LockScope::Transaction);
    assert_eq!(held.release_all(), 2);
    assert_eq!(
        held.depth(LockKey::from_big_int(12), LockScope::Transaction),
        1
    );
}

#[test]
fn published_seed_zero_case_of_the_algorithm() {
    // The published initial state is `a = b = c = 0x9e3779b9 + len + 3923095`; with an empty key
    // and a zero seed the only mixing left is `final(a, b, c)`, so the result is fixed by the
    // published constants alone.
    let expected = {
        let (mut a, mut b, mut c) = (
            0x9e37_79b9u32.wrapping_add(3_923_095),
            0x9e37_79b9u32.wrapping_add(3_923_095),
            0x9e37_79b9u32.wrapping_add(3_923_095),
        );
        oracle::oracle_final(&mut a, &mut b, &mut c);
        ((u64::from(b)) << 32) | u64::from(c)
    };
    assert_eq!(hash_bytes_extended(b"", 0), expected);
    assert_eq!(oracle::oracle_hash(b"", 0), expected);
}
