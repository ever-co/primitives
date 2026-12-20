// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

//! Replays the published vectors of `spec/advisory-lock/vectors/keys.json`.
//!
//! The file is generated from `spec/advisory-lock/registry.json` by
//! `cargo run --locked --package ever-advisory-lock --example keys`, which
//! `tools/advisory-lock-vectors.mjs` runs in CI, and the TypeScript twin replays the same file.
//! The expected values checked here come from three places that are not the crate: the join rule and
//! the refusal codes of `spec/advisory-lock/README.md`, the seed spelled in
//! `spec/advisory-lock/registry.json`, and the independent transliteration of PostgreSQL's
//! `hash_bytes_extended` in `tests/common/oracle.rs`.

use ever_advisory_lock::{Domain, KeySpace, Member, RegistryError, load_registry};
use serde_json::Value;

#[path = "common/oracle.rs"]
mod oracle;

type Failure = Box<dyn std::error::Error>;

const VECTORS: &str = include_str!("../../../spec/advisory-lock/vectors/keys.json");
const REGISTRY: &str = include_str!("../../../spec/advisory-lock/registry.json");

fn document() -> Result<Value, Failure> {
    Ok(serde_json::from_str(VECTORS)?)
}

fn published_seed() -> Result<u64, Failure> {
    // The hex spelling the registry file publishes, read here rather than taken from the crate.
    let hex = document()?
        .get("seed")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    Ok(u64::from_str_radix(&hex, 16)?)
}

fn rows(field: &str) -> Vec<Value> {
    document()
        .unwrap_or_else(|error| panic!("{error}"))
        .get(field)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn text(row: &Value, field: &str) -> String {
    row.get(field)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

#[test]
fn the_vectors_publish_the_seed_the_registry_publishes() -> Result<(), Failure> {
    let registry = load_registry(REGISTRY)?;
    assert_eq!(
        document()?.get("seed").and_then(Value::as_str),
        Some(format!("{:016x}", registry.seed().get()).as_str()),
        "a vector file must not quietly carry a different seed from the registry"
    );
    assert_eq!(registry.seed().get(), published_seed()?);
    Ok(())
}

#[test]
fn every_published_key_is_the_published_join_hashed_by_the_published_algorithm()
-> Result<(), Failure> {
    let seed = published_seed()?;
    let registry = load_registry(REGISTRY)?;
    let keys = rows("keys");
    // spec/advisory-lock/README.md: the name is `<domain>:<member>`, one separator, domain first.
    let expected_rows = registry
        .domains()
        .filter(|entry| entry.space() == KeySpace::BigInt)
        .count()
        * 4;
    assert_eq!(
        keys.len(),
        expected_rows,
        "one row per registered bigint member"
    );
    for row in &keys {
        let domain = text(row, "domain");
        let member = text(row, "member");
        let name = text(row, "name");
        assert_eq!(
            name,
            format!("{domain}:{member}"),
            "the join rule is what is hashed"
        );
        let hashed = oracle::oracle_hash(name.as_bytes(), seed) as i64;
        assert_eq!(
            text(row, "key"),
            hashed.to_string(),
            "{name} must hash to what PostgreSQL hashes"
        );
        assert_eq!(
            text(row, "sql"),
            format!("SELECT hashtextextended('{name}', {seed});"),
            "every published key is provable in SQL"
        );
        let key = registry.key_for(&Domain::new(&domain)?, &Member::new(&member)?)?;
        assert_eq!(key.bigint(), Some(hashed));
        assert_eq!(key.space(), KeySpace::BigInt);
    }
    Ok(())
}

#[test]
fn every_published_pair_key_carries_the_allocated_key1() -> Result<(), Failure> {
    let seed = published_seed()?;
    let registry = load_registry(REGISTRY)?;
    let pairs = rows("pairKeys");
    let expected_rows = registry
        .domains()
        .filter(|entry| entry.space() == KeySpace::Pair)
        .count()
        * 4;
    assert_eq!(
        pairs.len(),
        expected_rows,
        "one row per registered pair member"
    );
    for row in &pairs {
        let domain = text(row, "domain");
        let member = text(row, "member");
        assert_eq!(text(row, "name"), format!("{domain}:{member}"));
        let entry = registry
            .spec_of(&domain)
            .unwrap_or_else(|| panic!("{domain} is not registered"));
        assert_eq!(
            row.get("registeredKey1").and_then(Value::as_i64),
            Some(i64::from(entry.key1().unwrap_or_default()))
        );
        let key = registry.pair_key_for(&Domain::new(&domain)?, &Member::new(&member)?)?;
        let (key1, key2) = key.pair().unwrap_or_default();
        assert_eq!(
            row.get("key1").and_then(Value::as_i64),
            Some(i64::from(key1))
        );
        assert_eq!(
            row.get("key2").and_then(Value::as_i64),
            Some(i64::from(key2))
        );
        assert_eq!(
            key2,
            oracle::oracle_hash(format!("{domain}:{member}").as_bytes(), seed) as i64 as i32,
            "key2 is the low half of the same published derivation"
        );
    }
    Ok(())
}

#[test]
fn the_published_name_refusals_carry_the_codes_the_spec_names() -> Result<(), Failure> {
    let refusals = rows("nameRefusals");
    assert_eq!(refusals.len(), 10);
    for row in &refusals {
        let domain = text(row, "domain");
        let member = text(row, "member");
        let expected = text(row, "code");
        let actual = match Domain::new(&domain) {
            Err(error) => error.code(),
            Ok(domain) => match Member::new(&member) {
                Ok(_) => panic!("a name the spec refuses was accepted: {domain:?} {member:?}"),
                Err(error) => error.code(),
            },
        };
        assert_eq!(
            actual, expected,
            "{domain:?} {member:?} must be refused as {expected}"
        );
    }
    Ok(())
}

#[test]
fn the_published_registry_refusals_are_refused_by_the_registry() -> Result<(), Failure> {
    let registry = load_registry(REGISTRY)?;
    let refusals = rows("registryRefusals");
    assert_eq!(refusals.len(), 2);
    for row in &refusals {
        let domain = text(row, "domain");
        let member = text(row, "member");
        let expected = text(row, "code");
        let error = registry
            .key_for(&Domain::new(&domain)?, &Member::new(&member)?)
            .err()
            .unwrap_or_else(|| panic!("{domain} must not be derivable"));
        assert_eq!(error.code(), expected, "{error}");
    }
    assert_eq!(
        registry
            .key_for(
                &Domain::new("unallocated_domain")?,
                &Member::new("primary")?
            )
            .err(),
        Some(RegistryError::UnknownDomain(
            "unallocated_domain".to_owned()
        )),
        "L-1: a domain nobody allocated has no key a product can derive"
    );
    Ok(())
}
