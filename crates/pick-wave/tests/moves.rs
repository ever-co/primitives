// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_pick_wave::{PickWaveRequest, decide_pick_wave};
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
    let cases: Vec<Case> =
        serde_json::from_str(include_str!("../../../spec/pick-wave/vectors/moves.json"))?;
    assert_eq!(cases.len(), 40);
    for case in cases {
        match from_value::<PickWaveRequest>(case.input.clone()) {
            Ok(request) => {
                assert!(case.code.is_none(), "{}", case.name);
                assert_eq!(case.input, to_value(&request)?, "{}", case.name);
                assert_eq!(
                    case.expected,
                    Some(to_value(decide_pick_wave(&request))?),
                    "{}",
                    case.name
                );
            }
            Err(_) => {
                assert!(case.expected.is_none(), "{}", case.name);
                assert_eq!(
                    case.code.as_deref(),
                    Some("PICK_WAVE_INVALID_INPUT"),
                    "{}",
                    case.name
                );
            }
        }
    }
    Ok(())
}

#[test]
fn states_must_be_strings() {
    for input in [
        r#"{"status":{"DRAFT":null},"action":"release","binned":[]}"#,
        r#"{"status":"PICKED","action":"close","lists":[{"PICKED":null}]}"#,
        r#"{"status":"RELEASED","action":"cancel","lines":[{"PENDING":null}]}"#,
        r#"{"status":"RELEASED","action":{"start":null}}"#,
    ] {
        assert!(
            serde_json::from_str::<PickWaveRequest>(input).is_err(),
            "{input}"
        );
    }
}
