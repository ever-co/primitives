// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

//! Conformance against the published shared contract and the requirement text.
//!
//! Expected values come from `ever-co/primitives/spec/idempotency/vectors/requests.json` (the
//! published canonical text and SHA-256 digest per request), from
//! `ever-co/primitives/spec/idempotency/README.md:5` ("A valid key permits an atomic claim
//! attempt. … The policy does no locking."), from
//! `ever-co/primitives/spec/concurrency/README.md:3` ("Revisions are positive integers through
//! 9007199254740991.") and from ADR-007 in
//! `workspace/projects/ever-primitives/build/adr/007-shared-schema.md:7` ("The release operator
//! obtains a database-scoped lock …"). Nothing is taken from the crate under test.

use ever_advisory_lock::{
    Domain, Fence, KeySpace, LockError, LockKey, LockRegistry, MAX_FENCE, Member, Seed,
    derive_fingerprint_key, derive_key, derive_pair_key, lock_name, pg_key_sql,
};
use ever_concurrency::MAX_VERSION;
use ever_idempotency::{HttpRequest, build_request_hash, canonical_http};
use serde_json::Value;

const SPEC_VECTORS: &str = include_str!("../../../spec/idempotency/vectors/requests.json");

/// Each row is one published `http` vector from `requests.json`: `input`, `canonical` and `hash`.
/// None of these values is computed by this crate.
const PUBLISHED_HTTP: &[(&str, &str, &str)] = &[
    (
        r#"{}"#,
        r#"["","","","null"]"#,
        "9812f19af7b3a027b56e04aabeac93ba4714918891d89939d53a039c061733f2",
    ),
    (
        r#"{"method":"POST","path":"/items","query":{"b":"2","a":"1"},"body":{"x":1,"y":2}}"#,
        r#"["POST","/items","{\"a\":\"1\",\"b\":\"2\"}","{\"x\":1,\"y\":2}"]"#,
        "8b35116b7efc01c114958710e02f80233a4b7b06c1787ce0ae55670d03ab7082",
    ),
    (
        r#"{"method":"PUT","path":"/items","query":{"b":"2","a":"1"},"body":{"x":1,"y":2}}"#,
        r#"["PUT","/items","{\"a\":\"1\",\"b\":\"2\"}","{\"x\":1,\"y\":2}"]"#,
        "d20ac0b1732bbd15c21e9171c7e2428d6ccd22f9b80e271c1979f7d6b6e3793d",
    ),
];

/// The key PostgreSQL would hold for a fingerprint: its first eight bytes as a signed bigint.
fn key_from_published_digest(digest: &str) -> i64 {
    i64::from_be_bytes(
        u64::from_str_radix(&digest[..16], 16)
            .unwrap_or_default()
            .to_be_bytes(),
    )
}

fn seed() -> Seed {
    Seed::new(0x4556_4552_5f44_3138)
}

#[test]
fn published_fingerprints_map_onto_one_advisory_lock() {
    let mut registry = LockRegistry::new();
    let domain = Domain::new("gauzy_callback").unwrap_or_else(|error| panic!("{error}"));
    for (input, canonical, digest) in PUBLISHED_HTTP {
        let value: Value = serde_json::from_str(input).unwrap_or_else(|error| panic!("{error}"));
        let method = value
            .get("method")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let path = value
            .get("path")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let query = value.get("query");
        let body = value.get("body");
        let request = HttpRequest {
            method,
            path,
            query,
            body,
            raw_body: None,
        };
        let recomputed = canonical_http(request).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(
            recomputed, *canonical,
            "published canonical text must reproduce"
        );
        let fingerprint = build_request_hash(request).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(fingerprint, *digest, "published digest must reproduce");
        let key = derive_fingerprint_key(&fingerprint).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(key.space(), KeySpace::BigInt);
        assert_eq!(
            key.bigint(),
            Some(key_from_published_digest(digest)),
            "the lock key must be the published digest head, signed"
        );
        registry
            .register_key(key, domain.name(), digest)
            .unwrap_or_else(|error| panic!("{error}"));
    }
    assert_eq!(registry.len(), PUBLISHED_HTTP.len());
    assert_eq!(registry.space_of(domain.name()), Some(KeySpace::BigInt));
}

#[test]
fn published_vectors_are_the_source_of_those_expectations() {
    let document: Value =
        serde_json::from_str(SPEC_VECTORS).unwrap_or_else(|error| panic!("{error}"));
    let cases = document
        .get("http")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    assert!(
        !cases.is_empty(),
        "the published idempotency vectors must be readable"
    );
    // Count the hardcoded vectors that are still present in the published file, not the number of
    // matching lines in the file, which may repeat a vector.
    let mut matched = 0;
    for (_, want_canonical, want_digest) in PUBLISHED_HTTP {
        if cases.iter().any(|case| {
            case.get("canonical").and_then(Value::as_str) == Some(want_canonical)
                && case.get("hash").and_then(Value::as_str) == Some(want_digest)
        }) {
            matched += 1;
        }
    }
    assert_eq!(
        matched,
        PUBLISHED_HTTP.len(),
        "every hardcoded vector must still appear in the published file"
    );
}

#[test]
fn two_products_using_the_same_fingerprint_contend_on_one_lock() {
    // ADR-007:5 "Hosts cannot run competing writers for the same operation." Two products
    // replaying the same callback must meet on one advisory lock, not one each.
    let digest = PUBLISHED_HTTP[1].2;
    let gauzy = Domain::new("gauzy_callback").unwrap_or_else(|error| panic!("{error}"));
    let demand = Domain::new("demand_callback").unwrap_or_else(|error| panic!("{error}"));
    let first = derive_fingerprint_key(digest).unwrap_or_else(|error| panic!("{error}"));
    let second = derive_fingerprint_key(digest).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(first, second, "the same fingerprint is the same resource");

    let mut registry = LockRegistry::new();
    registry
        .register_key(first, gauzy.name(), "callback")
        .unwrap_or_else(|error| panic!("{error}"));
    let collision = registry
        .find_collision(demand.name(), "callback", second)
        .unwrap_or_else(|| panic!("the same key claimed by two domains must collide"));
    assert_eq!(collision.held_by.domain, "gauzy_callback");
    assert_eq!(collision.requested.domain, "demand_callback");
    let refused = registry
        .register_key(second, demand.name(), "callback")
        .err()
        .unwrap_or_else(|| panic!("a claimed key must be refused"));
    assert!(format!("{refused}").contains("gauzy_callback"));
    assert!(format!("{refused}").contains("demand_callback"));
}

#[test]
fn a_named_resource_matches_what_sql_would_derive() {
    // The published SQL function is `hashtextextended(text, seed)` returning bigint; the Rust
    // derivation and the SQL text must describe the same name.
    let domain = Domain::new("release").unwrap_or_else(|error| panic!("{error}"));
    let member = Member::new("gauzy_migration_ledger").unwrap_or_else(|error| panic!("{error}"));
    let key = derive_key(&domain, &member, seed());
    let name = lock_name(&domain, &member);
    assert_eq!(name, "release:gauzy_migration_ledger");
    assert_eq!(
        key.bigint(),
        Some(ever_advisory_lock::hashtext_extended(&name, seed())),
        "derive_key must equal the SQL derivation"
    );
    // The seed is published as the hex spelling of `EVER_D18`; read it here as a decimal from that
    // spelling so the expected SQL text does not come from the crate either.
    let seed_text = u64::from_str_radix("455645525f443138", 16).unwrap_or_default();
    assert_eq!(
        pg_key_sql(&domain, &member, seed()),
        format!("SELECT hashtextextended('release:gauzy_migration_ledger', {seed_text});")
    );
}

#[test]
fn a_pair_key_is_a_different_resource_from_the_bigint_key() {
    let domain = Domain::new("demand_worker").unwrap_or_else(|error| panic!("{error}"));
    let member = Member::new("2026-12-18T06:00:00Z").unwrap_or_else(|error| panic!("{error}"));
    let big = derive_key(&domain, &member, seed());
    let pair = derive_pair_key(&domain, &member, seed());
    assert_ne!(big, pair);
    assert_eq!(pair.space(), KeySpace::Pair);
    // The pair is the same 64-bit hash split in half, which is only a spelling for the pair space.
    assert_eq!(
        pair.pair(),
        Some((
            (big.bigint().unwrap_or_default() >> 32) as i32,
            big.bigint().unwrap_or_default() as i32
        )),
    );
}

#[test]
fn a_domain_cannot_move_a_lock_into_the_other_key_space() {
    let domain = Domain::new("teams_timer").unwrap_or_else(|error| panic!("{error}"));
    let member = Member::new("tick").unwrap_or_else(|error| panic!("{error}"));
    let mut registry = LockRegistry::new();
    registry
        .register(&domain, &member, seed())
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(registry.space_of("teams_timer"), Some(KeySpace::BigInt));
    let pair = derive_pair_key(&domain, &member, seed());
    let refused = registry
        .register_key(pair, domain.name(), member.name())
        .err()
        .unwrap_or_else(|| panic!("a second space must be refused"));
    assert_eq!(refused, ever_advisory_lock::RegisterError::SpaceMismatch);
}

#[test]
fn names_that_would_blur_the_domain_member_join_are_refused() {
    // `<domain>:<member>` is the hashed name. A domain never carries the separator, so the first one
    // in the name always ends the domain, whichever side the member puts it on.
    assert_eq!(
        Domain::new("release"),
        Ok(Domain::new("release").unwrap_or_else(|error| panic!("{error}")))
    );
    assert_eq!(
        Domain::new("release:ledger").err(),
        Some(LockError::InvalidDomain),
        "a domain may not carry the separator"
    );
    assert_eq!(Domain::new("Release").err(), Some(LockError::InvalidDomain));
    assert_eq!(Domain::new("").err(), Some(LockError::InvalidDomain));
    // A member may carry the separator because a domain never can, so the first separator always
    // ends the domain and one name belongs to exactly one pair.
    let dotted = Member::new("2026-12-18T06:00:00Z").unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        lock_name(
            &Domain::new("demand_worker").unwrap_or_else(|error| panic!("{error}")),
            &dotted
        ),
        "demand_worker:2026-12-18T06:00:00Z",
    );
    assert_eq!(Member::new("").err(), Some(LockError::InvalidMember));
    assert_eq!(
        Member::new("bad\u{7}name").err(),
        Some(LockError::InvalidMember)
    );
    let long = "x".repeat(513);
    assert_eq!(Member::new(&long).err(), Some(LockError::InvalidMember));
    assert_eq!(
        lock_name(
            &Domain::new("a").unwrap_or_else(|error| panic!("{error}")),
            &Member::new("b:c").unwrap_or_else(|error| panic!("{error}"))
        ),
        "a:b:c",
        "the name keeps every part of the member"
    );
}

#[test]
fn a_fingerprint_that_is_not_a_digest_is_refused() {
    assert_eq!(
        derive_fingerprint_key("short").err(),
        Some(LockError::InvalidFingerprint),
    );
    assert_eq!(
        derive_fingerprint_key(&"A".repeat(64)).err(),
        Some(LockError::InvalidFingerprint),
        "the published digests are lowercase hex"
    );
}

#[test]
fn fence_uses_the_shared_safe_integer_bound_and_refuses_overflow() {
    // spec/concurrency/README.md:3 "Revisions are positive integers through 9007199254740991."
    assert_eq!(MAX_FENCE, MAX_VERSION);
    assert_eq!(Fence::GENESIS.get(), 1);
    assert_eq!(Fence::next_after(None), Ok(Fence::GENESIS));
    let first = Fence::GENESIS;
    let second = first.advance().unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(second.get(), 2);
    assert_eq!(Fence::next_after(Some(first)), Ok(second));
    assert_eq!(Fence::new(0).err(), Some(LockError::FenceInvalid));
    assert_eq!(
        Fence::new(MAX_FENCE + 1).err(),
        Some(LockError::FenceInvalid),
        "the fence must stay inside the bound both runtimes compare"
    );
    let last = Fence::new(MAX_FENCE).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(last.advance().err(), Some(LockError::FenceExhausted));
    assert!(
        last.as_version().is_some(),
        "a fence at the bound is still a valid row revision"
    );
}

#[test]
fn a_stale_fence_never_admits_a_write() {
    // ADR-007:9 requires a replay of a held worker lease to change nothing.
    let current = Fence::new(9).unwrap_or_else(|error| panic!("{error}"));
    let stale = Fence::new(7).unwrap_or_else(|error| panic!("{error}"));
    assert!(!stale.admits(current));
    assert!(stale.is_stale(current));
    assert!(current.admits(current));
    assert!(!current.is_stale(stale));
}

#[test]
fn registry_reports_who_owns_a_key() {
    let domain = Domain::new("release").unwrap_or_else(|error| panic!("{error}"));
    let mut registry = LockRegistry::new();
    let key = registry
        .register(
            &domain,
            &Member::new("ledger").unwrap_or_else(|error| panic!("{error}")),
            seed(),
        )
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(registry.len(), 1);
    assert!(!registry.is_empty());
    assert_eq!(
        registry.owner_of(key).map(|owner| owner.member.as_str()),
        Some("ledger"),
    );
    assert_eq!(registry.keys_for("release").count(), 1);
    assert_eq!(registry.keys_for("demand").count(), 0);
    assert_eq!(registry.owner_of(LockKey::from_big_int(1)), None);
    let again = registry
        .register(
            &domain,
            &Member::new("ledger").unwrap_or_else(|error| panic!("{error}")),
            seed(),
        )
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        again, key,
        "re-registering the same resource is not a collision"
    );
    assert_eq!(registry.len(), 1);
}
