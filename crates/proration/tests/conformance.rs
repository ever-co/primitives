// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_proration::{RecurringChange, prorate_change};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Success {
    name: String,
    input: RecurringChange,
    expected: Value,
}
#[derive(Deserialize)]
struct Failure {
    name: String,
    input: RecurringChange,
    code: String,
}
#[derive(Deserialize)]
struct Vectors {
    cases: Vec<Success>,
    errors: Vec<Failure>,
}
fn vectors() -> serde_json::Result<Vectors> {
    serde_json::from_str(include_str!("../../../spec/proration/vectors/changes.json"))
}

#[test]
fn post_both_sides_then_net() -> Result<(), Box<dyn std::error::Error>> {
    let examples = vectors()?.cases;
    assert_eq!(examples.len(), 15);
    for case in examples {
        let result = prorate_change(&case.input)?;
        assert_eq!(
            serde_json::to_value(result)?,
            case.expected,
            "{}",
            case.name
        );
    }
    Ok(())
}

#[test]
fn invalid_domain_and_overflow() -> serde_json::Result<()> {
    let errors = vectors()?.errors;
    assert_eq!(errors.len(), 14);
    for case in errors {
        assert_eq!(
            prorate_change(&case.input).err().map(|error| error.code()),
            Some(case.code.as_str()),
            "{}",
            case.name
        );
    }
    Ok(())
}

#[test]
fn require_named_fields_and_exact_types() -> serde_json::Result<()> {
    let original = &vectors()?.cases[0].input;
    let mut record = serde_json::to_value(original)?;
    record["notes"] = json!("optional");
    assert_eq!(
        serde_json::from_value::<RecurringChange>(record.clone())?,
        *original
    );
    for key in [
        "previous",
        "next",
        "currency",
        "decimals",
        "periodMs",
        "remainingMs",
    ] {
        let mut missing = record.clone();
        if let Value::Object(ref mut map) = missing {
            map.remove(key);
        }
        assert!(serde_json::from_value::<RecurringChange>(missing).is_err());
    }
    for (field, value) in [
        ("previous", json!(0)),
        ("next", json!(false)),
        ("periodMs", json!("1")),
        ("remainingMs", json!(0.5)),
    ] {
        let mut invalid = record.clone();
        invalid[field] = value;
        assert!(serde_json::from_value::<RecurringChange>(invalid).is_err());
    }
    assert!(
        serde_json::from_value::<RecurringChange>(json!(["USD", 2, "1", "2", 30, 10])).is_err()
    );
    Ok(())
}
