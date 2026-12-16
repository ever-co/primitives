// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_concurrency::*;
use ever_errors::DomainError;
use serde::Deserialize;
use serde_json::{Value, json};
use std::task::{Context, Poll, Waker};

type Failure = Box<dyn std::error::Error>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Vectors {
    headers: Vec<Value>,
    values: Vec<Value>,
    preconditions: Vec<Value>,
    resolve: Vec<Value>,
    writes: Vec<Value>,
}
fn cases() -> Result<Vectors, Failure> {
    Ok(serde_json::from_str(include_str!(
        "../../../spec/concurrency/vectors/versions.json"
    ))?)
}
fn revision(value: &Value) -> Option<Version> {
    Version::new(value.as_u64()?).ok()
}
fn numbers(expectation: &Expectation) -> Vec<u64> {
    expectation.versions().iter().map(|v| v.get()).collect()
}
fn parse(raw: &Value) -> Result<Option<Expectation>, VersionError> {
    let value = if raw.is_array() { &raw[0] } else { raw };
    match value {
        Value::Null => parse_if_match(None),
        Value::String(s) => parse_if_match(Some(s)),
        _ => Err(VersionError::Invalid),
    }
}
#[test]
fn headers_and_values() -> Result<(), Failure> {
    let data = cases()?;
    assert_eq!((data.headers.len(), data.values.len()), (29, 13));
    for row in data.headers {
        let got = match parse(&row["value"]) {
            Ok(None) => Value::Null,
            Ok(Some(e)) => {
                json!({"status":"match","expectation":{"wildcard":e.wildcard(),"versions":numbers(&e)}})
            }
            Err(VersionError::Invalid) => json!({"status":"invalid","reason":"malformed"}),
            Err(e) => return Err(e.into()),
        };
        assert_eq!(got, row["expected"], "{row}");
    }
    for row in data.values {
        let v = &row["value"];
        let (tag, stored) = match v.as_str() {
            Some(s) => (parse_entity_tag(s), parse_entity_version(s)),
            None => (revision(v), revision(v)),
        };
        assert_eq!(tag.map(Version::get), row["tag"].as_u64(), "{row}");
        assert_eq!(stored.map(Version::get), row["stored"].as_u64(), "{row}");
        if let Some(tag) = tag {
            assert_eq!(parse_entity_tag(&tag.entity_tag()), Some(tag));
        }
    }
    Ok(())
}
#[test]
fn shared_preconditions() -> Result<(), Failure> {
    let rows = cases()?.preconditions;
    assert_eq!(rows.len(), 15);
    for row in rows {
        let input = &row["input"];
        let operation = if input["write"] == false {
            Operation::Read
        } else if input["required"] == false {
            Operation::OptionalWrite
        } else {
            Operation::RequiredWrite
        };
        let decision = evaluate_precondition(
            operation,
            input["ifMatch"].as_str(),
            input["exists"] != false,
            revision(&input["currentVersion"]),
        );
        let got = match decision {
            Precondition::Skip => json!({"action":"SKIP"}),
            Precondition::Require => json!({"action":"REQUIRE"}),
            Precondition::Invalid => json!({"action":"INVALID","reason":"malformed"}),
            Precondition::NotFound => json!({"action":"NOT_FOUND"}),
            Precondition::Conflict { expected, actual } => {
                json!({"action":"CONFLICT","expectedVersion":expected.get(),"actualVersion":actual.get()})
            }
            Precondition::Proceed {
                expected,
                expectation,
            } => {
                json!({"action":"PROCEED","expected":expected.map_or(0,Version::get),"versions":numbers(&expectation),"wildcard":expectation.wildcard()})
            }
        };
        assert_eq!(got, row["expected"], "{row}");
    }
    Ok(())
}
fn poll<T>(future: impl Future<Output = T>) -> Poll<T> {
    let mut pinned = std::pin::pin!(future);
    pinned
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
}
#[test]
fn deferred_resolution_and_errors() -> Result<(), Failure> {
    let rows = cases()?.resolve;
    assert_eq!(rows.len(), 9);
    for row in rows {
        let input = &row["expectation"];
        let items: Vec<_> = input["versions"]
            .as_array()
            .ok_or("versions")?
            .iter()
            .map(|v| revision(v).ok_or("version"))
            .collect::<Result<_, _>>()?;
        let mut reads = 0;
        let expectation = if input["wildcard"] == true {
            assert!(items.is_empty());
            Ok(Expectation::any())
        } else {
            Expectation::one_of(items)
        };
        let expected = revision(&row["expected"]);
        match expectation {
            Ok(e) => {
                let got = poll(e.resolve(|| {
                    reads += 1;
                    std::future::ready(Ok::<_, ()>(revision(&row["current"])))
                }));
                assert_eq!(got, Poll::Ready(Ok(expected)), "{row}");
            }
            Err(VersionError::Invalid) => assert!(expected.is_none()),
            Err(e) => return Err(e.into()),
        }
        assert_eq!(row["reads"], reads);
    }
    let any = Expectation::any();
    assert_eq!(
        poll(any.resolve(|| async { Err("unavailable") })),
        Poll::Ready(Err("unavailable"))
    );
    Ok(())
}
#[test]
fn shared_write_outcomes() -> Result<(), Failure> {
    let rows = cases()?.writes;
    assert_eq!(rows.len(), 6);
    for row in rows {
        let v = &row["input"];
        let outcome = evaluate_write(
            v["affected"].as_u64().ok_or("affected")?,
            v["expected"].as_u64().ok_or("expected")?,
            v["exists"] != false,
            revision(&v["actualVersion"]),
        )?;
        let got = match outcome {
            WriteOutcome::Written(version) => json!({"status":"written","version":version.get()}),
            WriteOutcome::Missing => json!({"status":"missing"}),
            WriteOutcome::Conflict {
                expected,
                actual: Some(actual),
            } => {
                json!({"status":"conflict","expectedVersion":expected,"actualVersion":actual.get()})
            }
            WriteOutcome::Conflict {
                expected,
                actual: None,
            } => json!({"status":"conflict","expectedVersion":expected}),
        };
        assert_eq!(got, row["expected"], "{row}");
    }
    Ok(())
}
#[test]
fn bounds_and_legacy_tags() -> Result<(), Failure> {
    for n in (0..4096).chain(MAX_VERSION - 4096..MAX_VERSION) {
        let next = bump_version(n)?;
        assert_eq!(next.get(), n + 1);
        assert_eq!(parse_entity_tag(&next.entity_tag()), Some(next));
    }
    for n in [MAX_VERSION, MAX_VERSION + 1, u64::MAX] {
        assert_eq!(bump_version(n), Err(VersionError::Exhausted));
        assert_eq!(
            evaluate_write(1, n, true, None),
            Err(VersionError::Exhausted)
        );
    }
    for (error, code) in [
        (VersionError::Invalid, "VERSION_INVALID"),
        (VersionError::Exhausted, "VERSION_EXHAUSTED"),
    ] {
        let domain: DomainError = error.try_into()?;
        assert_eq!(domain.code(), code);
    }
    for input in [
        "1,,2", "1,abc,3", "-1,-2", "\u{85}1", "\"", "W/\"", "＋1", "１２", "1.0", "2, *", "😀",
    ] {
        assert_eq!(parse_if_match(Some(input)), Err(VersionError::Invalid));
    }
    let list = parse_if_match(Some("\u{feff}2, \u{a0}1,2"))?.ok_or("list")?;
    assert_eq!(numbers(&list), [2, 1]);
    let values = (1..=8000)
        .map(|n| n.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let all = parse_if_match(Some(&format!("{values},{values}")))?.ok_or("list")?;
    assert_eq!(numbers(&all), (1..=8000).collect::<Vec<_>>());
    assert!(is_read_only_method("head"));
    assert!(!is_read_only_method("POST"));
    Ok(())
}
