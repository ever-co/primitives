// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_errors::{DomainError, ErrorDetail, InvalidError, is_valid_code};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Deserialize)]
struct Case {
    code: String,
    valid: bool,
}

#[test]
fn shared_codes_apply_to_both_construction_and_decoding() -> serde_json::Result<()> {
    let cases: Vec<Case> =
        serde_json::from_str(include_str!("../../../spec/errors/vectors/codes.json"))?;
    assert!(!cases.is_empty());
    for Case { code, valid } in cases {
        assert_eq!(is_valid_code(&code), valid, "{code:?}");
        assert_eq!(DomainError::new(&code, "", BTreeMap::new()).is_ok(), valid);
        let wire = json!({"code":code,"message":"","details":{}});
        assert_eq!(serde_json::from_value::<DomainError>(wire).is_ok(), valid);
    }
    Ok(())
}

#[test]
fn wire_round_trip() -> Result<(), Box<dyn std::error::Error>> {
    let mut details = BTreeMap::new();
    details.insert("amount".into(), ErrorDetail::Number(10.5));
    details.insert("reason".into(), ErrorDetail::Text("timeout".into()));
    details.insert("retryable".into(), ErrorDetail::Bool(true));
    details.insert("reference".into(), ErrorDetail::Null);
    let error = DomainError::new("HOLD_EXPIRED", "Reservation expired", details)?;
    let wire = serde_json::to_value(&error)?;
    assert_eq!(
        wire,
        json!({
            "code":"HOLD_EXPIRED", "message":"Reservation expired",
            "details":{"amount":10.5, "reason":"timeout", "retryable":true, "reference":null}
        })
    );
    assert_eq!(error, serde_json::from_value::<DomainError>(wire)?);
    assert_eq!(error.to_string(), "HOLD_EXPIRED: Reservation expired");
    Ok(())
}

#[test]
fn reject_ambiguous_details_and_non_finite_numbers() {
    for number in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let details = BTreeMap::from([("n".into(), ErrorDetail::Number(number))]);
        assert_eq!(
            DomainError::new("E2", "d", details),
            Err(InvalidError::NonFiniteNumber)
        );
    }
    for details in [json!({"a":[]}), json!({"a":{}}), Value::Null, json!([])] {
        assert!(
            serde_json::from_value::<DomainError>(
                json!({"code":"E2","message":"","details":details})
            )
            .is_err()
        );
    }
    for data in [
        json!({"code":"E2","message":""}),
        json!({"code":"E2","message":"","details":{},"stack":"ignored"}),
    ] {
        assert!(serde_json::from_value::<DomainError>(data).is_err());
    }
}
