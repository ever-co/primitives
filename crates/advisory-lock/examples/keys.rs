// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

//! Writes `spec/advisory-lock/vectors/keys.json` from the published key-space registry.
//!
//! `node tools/advisory-lock-vectors.mjs --write` runs this example and stores what it prints;
//! `node tools/advisory-lock-vectors.mjs` (what CI runs) compares the committed file with this
//! output and fails when they differ. The vectors are therefore never hand-edited: the file is a
//! rendering of `spec/advisory-lock/registry.json` plus the fixed corpora below.
//!
//! The values here are not an authority on their own. `tests/oracle.rs` re-implements PostgreSQL's
//! `hash_bytes_extended` from the released C, `tests/pg_semantics.rs` checks the crate against that
//! oracle, and `tests/vectors.rs` and `packages/advisory-lock/test/advisory-lock.test.cjs` check
//! both runtimes against this file.

use ever_advisory_lock::{Domain, KeySpace, Member, load_registry, lock_name};
use serde_json::{Value, json};
use std::io::{self, Write};

/// One member per shape a lock is taken for: a single resource, one scheduled occurrence, one
/// tenant-and-organization scope, and one worker that must name itself.
const MEMBERS: [&str; 4] = [
    "primary",
    "2026-12-19T03:00:00Z",
    "tenant-7:org-11",
    "worker-01",
];

/// Names every runtime must refuse, with the code each runtime must answer. Each expected code
/// quotes a sentence of `spec/advisory-lock/README.md`; the example refuses the name itself and
/// stops if the crate answers a different code, so a rule change breaks generation rather than
/// quietly rewriting the file.
fn name_refusals() -> Vec<(String, String, &'static str)> {
    vec![
        (String::new(), "primary".to_owned(), "LOCK_DOMAIN_INVALID"),
        (
            "Release".to_owned(),
            "primary".to_owned(),
            "LOCK_DOMAIN_INVALID",
        ),
        (
            "gauzy:release".to_owned(),
            "primary".to_owned(),
            "LOCK_DOMAIN_INVALID",
        ),
        (
            "1release".to_owned(),
            "primary".to_owned(),
            "LOCK_DOMAIN_INVALID",
        ),
        (
            "release_name_longer_than_the_thirty_two_byte_limit_of_the_spec".to_owned(),
            "primary".to_owned(),
            "LOCK_DOMAIN_INVALID",
        ),
        (
            "gauzy_release".to_owned(),
            String::new(),
            "LOCK_MEMBER_INVALID",
        ),
        (
            "gauzy_release".to_owned(),
            " padded ".to_owned(),
            "LOCK_MEMBER_INVALID",
        ),
        (
            "gauzy_release".to_owned(),
            "worker\u{1}inside".to_owned(),
            "LOCK_MEMBER_INVALID",
        ),
        (
            "gauzy_release".to_owned(),
            "trailing ".to_owned(),
            "LOCK_MEMBER_INVALID",
        ),
        (
            "gauzy_release".to_owned(),
            "x".repeat(513),
            "LOCK_MEMBER_INVALID",
        ),
    ]
}

/// Registry refusals: a domain nobody allocated, and a registered pair domain asked for as a
/// bigint key.
const REGISTRY_REFUSALS: [(&str, &str, &str); 2] = [
    (
        "unallocated_domain",
        "primary",
        "LOCK_REGISTRY_DOMAIN_UNKNOWN",
    ),
    ("gauzy_report_build", "primary", "LOCK_KEY_SPACE_MISMATCH"),
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let text = include_str!("../../../spec/advisory-lock/registry.json");
    let registry = load_registry(text)?;
    let seed = registry.seed();

    let mut keys: Vec<Value> = Vec::new();
    let mut pair_keys: Vec<Value> = Vec::new();
    for spec in registry.domains() {
        let domain = Domain::new(spec.name())?;
        for member_name in MEMBERS {
            let member = Member::new(member_name)?;
            let name = lock_name(&domain, &member);
            match spec.space() {
                KeySpace::BigInt => {
                    let key = registry.key_for(&domain, &member)?;
                    keys.push(json!({
                        "domain": spec.name(),
                        "member": member_name,
                        "name": name,
                        "product": spec.product(),
                        "key": key.bigint().map(|value| value.to_string()).unwrap_or_default(),
                        "sql": registry.sql_for(&domain, &member)?,
                    }));
                }
                KeySpace::Pair => {
                    let key = registry.pair_key_for(&domain, &member)?;
                    let (key1, key2) = key.pair().unwrap_or_default();
                    pair_keys.push(json!({
                        "domain": spec.name(),
                        "member": member_name,
                        "name": name,
                        "product": spec.product(),
                        "registeredKey1": spec.key1(),
                        "key1": key1,
                        "key2": key2,
                    }));
                }
            }
        }
    }

    let mut refusals: Vec<Value> = Vec::new();
    for (domain, member, expected) in name_refusals() {
        let actual = match Domain::new(&domain) {
            Err(error) => error.code(),
            Ok(domain) => match Member::new(&member) {
                Ok(member) => {
                    let name = lock_name(&domain, &member);
                    return Err(format!("a name that must be refused was accepted: {name}").into());
                }
                Err(error) => error.code(),
            },
        };
        if actual != expected {
            return Err(format!(
                "expected {expected} for domain {domain:?}, the crate said {actual}"
            )
            .into());
        }
        refusals.push(json!({ "domain": domain, "member": member, "code": expected }));
    }

    let mut registry_refusals: Vec<Value> = Vec::new();
    for (domain_name, member_name, expected) in REGISTRY_REFUSALS {
        let domain = Domain::new(domain_name)?;
        let member = Member::new(member_name)?;
        let actual = registry
            .key_for(&domain, &member)
            .err()
            .map(|error| error.code())
            .unwrap_or("accepted");
        if actual != expected {
            return Err(format!(
                "expected {expected} for {domain_name}, the registry said {actual}"
            )
            .into());
        }
        registry_refusals.push(json!({
            "domain": domain_name,
            "member": member_name,
            "code": expected,
        }));
    }

    let document = json!({
        "version": 1,
        "seed": format!("{:016x}", seed.get()),
        "generatedBy": "cargo run --locked --quiet --package ever-advisory-lock --example keys",
        "keys": keys,
        "pairKeys": pair_keys,
        "nameRefusals": refusals,
        "registryRefusals": registry_refusals,
    });

    let mut out = io::stdout().lock();
    out.write_all(serde_json::to_string_pretty(&document)?.as_bytes())?;
    out.write_all(b"\n")?;
    out.flush()?;
    Ok(())
}
