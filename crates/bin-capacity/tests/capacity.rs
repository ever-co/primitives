// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_bin_capacity::{Capacity, check_bin_capacity};
use serde::Deserialize;
use serde_json::{Value, to_value};

#[derive(Deserialize)]
struct Case {
    name: String,
    input: Input,
    expected: Option<Value>,
    code: Option<String>,
}

#[derive(Deserialize)]
struct Input {
    requested: String,
    capacity: Option<Limit>,
    factor: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Limit {
    quantity: String,
    unit_declared: bool,
}

#[test]
fn shared_cases() -> Result<(), Box<dyn std::error::Error>> {
    let cases: Vec<Case> = serde_json::from_str(include_str!(
        "../../../spec/bin-capacity/vectors/capacity.json"
    ))?;
    assert_eq!(cases.len(), 34);
    for case in cases {
        let input = case.input;
        let capacity = input.capacity.as_ref().map(|limit| Capacity {
            quantity: &limit.quantity,
            unit_declared: limit.unit_declared,
        });
        match check_bin_capacity(&input.requested, capacity, input.factor.as_deref()) {
            Ok(value) => {
                assert!(case.code.is_none(), "{}", case.name);
                assert_eq!(case.expected, Some(to_value(value)?), "{}", case.name);
            }
            Err(error) => {
                assert!(case.expected.is_none(), "{}", case.name);
                assert_eq!(case.code.as_deref(), Some(error.code()), "{}", case.name);
            }
        }
    }
    Ok(())
}
