// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_bulk::{BulkError, Strategy, plan_bulk};
use serde::Deserialize;
use serde_json::{Value, json, to_value};

type Check = Result<(), Box<dyn std::error::Error>>;

#[derive(Deserialize)]
struct Case {
    name: String,
    request: Value,
    limits: Value,
    expected: Option<Value>,
    code: Option<String>,
}

#[test]
fn shared_examples() -> Check {
    let rows: Vec<Case> =
        serde_json::from_str(include_str!("../../../spec/bulk/vectors/requests.json"))?;
    assert_eq!(rows.len(), 37);
    for row in rows {
        match plan_bulk(&row.request, &row.limits) {
            Ok(plan) => {
                assert!(row.code.is_none(), "{}", row.name);
                assert_eq!(Some(to_value(plan)?), row.expected, "{}", row.name);
            }
            Err(error) => {
                assert!(row.expected.is_none(), "{}", row.name);
                assert_eq!(Some(error.code()), row.code.as_deref(), "{}", row.name);
            }
        }
    }
    Ok(())
}

#[test]
fn limit_precedes_item_and_mode_validation() -> Check {
    let limits = json!({});
    let mut items = vec![json!({}); 500];
    assert_eq!(
        plan_bulk(&json!({"items":items}), &limits)?.pending.len(),
        500
    );
    items.push(Value::Null);
    assert_eq!(
        plan_bulk(&json!({"items":items,"mode":"unknown"}), &limits),
        Err(BulkError::LimitExceeded)
    );
    assert_eq!(
        plan_bulk(&json!({"items":items}), &json!({"cap":501.0}))?
            .pending
            .len(),
        500
    );
    Ok(())
}

#[test]
fn independent_positions_and_atomic_refusals() -> Check {
    for mask in 0..256 {
        let items: Vec<_> = (0..8)
            .map(|pos| {
                if mask & (1 << pos) != 0 {
                    json!({"op":"create"})
                } else {
                    Value::Null
                }
            })
            .collect();
        let partial = plan_bulk(&json!({"items":items}), &json!({}))?;
        let atomic = plan_bulk(&json!({"items":items,"atomic":true}), &json!({}))?;
        assert_eq!(partial.issues, atomic.issues);
        assert_eq!(partial.pending.len() + partial.issues.len(), 8);
        for pending in partial.pending {
            assert_ne!(mask & (1 << pending.index), 0);
        }
        if mask == 255 {
            assert_eq!(atomic.strategy, Strategy::Atomic);
            assert_eq!(atomic.pending.len(), 8);
        } else {
            assert_eq!(atomic.strategy, Strategy::Refuse);
            assert!(atomic.pending.is_empty());
        }
    }
    Ok(())
}
