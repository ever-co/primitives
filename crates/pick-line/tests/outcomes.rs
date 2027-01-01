// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_pick_line::{PickLineRequest, decide_pick_line};
use serde::Deserialize;
use serde_json::{Value, from_value, to_value};

#[derive(Deserialize)]
struct Case {
    name: String,
    input: Value,
    expected: Option<Value>,
    code: Option<String>,
}

#[test]
fn shared_cases() -> Result<(), Box<dyn std::error::Error>> {
    let cases: Vec<Case> = serde_json::from_str(include_str!(
        "../../../spec/pick-line/vectors/outcomes.json"
    ))?;
    assert_eq!(cases.len(), 65);
    for case in cases {
        match from_value::<PickLineRequest>(case.input.clone()) {
            Ok(request) => {
                assert!(case.code.is_none(), "{}", case.name);
                assert_eq!(case.input, to_value(request)?, "{}", case.name);
                assert_eq!(
                    case.expected,
                    Some(to_value(decide_pick_line(&request))?),
                    "{}",
                    case.name
                );
            }
            Err(_) => {
                assert!(case.expected.is_none(), "{}", case.name);
                assert_eq!(
                    case.code.as_deref(),
                    Some("PICK_LINE_INVALID_INPUT"),
                    "{}",
                    case.name
                );
            }
        }
    }
    Ok(())
}
