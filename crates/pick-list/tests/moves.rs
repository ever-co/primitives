// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_pick_list::{
    PickLineStatus, PickListCounts, PickListRequest, count_pick_list_lines, decide_pick_list,
};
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
        serde_json::from_str(include_str!("../../../spec/pick-list/vectors/moves.json"))?;
    assert_eq!(cases.len(), 48);
    for case in cases {
        match from_value::<PickListRequest>(case.input.clone()) {
            Ok(request) => {
                assert!(case.code.is_none(), "{}", case.name);
                assert_eq!(case.input, to_value(&request)?, "{}", case.name);
                assert_eq!(
                    case.expected,
                    Some(to_value(decide_pick_list(&request))?),
                    "{}",
                    case.name
                );
            }
            Err(_) => {
                assert!(case.expected.is_none(), "{}", case.name);
                assert_eq!(
                    case.code.as_deref(),
                    Some("PICK_LIST_INVALID_INPUT"),
                    "{}",
                    case.name
                );
            }
        }
    }
    Ok(())
}

#[test]
fn short_picks_contribute_to_both_counts() {
    use PickLineStatus::*;
    let rows = [Pending, Short, Short, Picked, Skipped, Canceled];
    assert_eq!(
        count_pick_list_lines(&rows),
        PickListCounts {
            line_count: 6,
            pending_count: 1,
            picked_count: 3,
            short_count: 3,
        }
    );
}
