// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_order_lifecycle::{
    OrderStatus, OrderTransitionContext, TransitionDenied, can_transition_order, order_successors,
    plan_order_transition,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Deserialize)]
struct Vectors {
    baseline: Value,
    successors: BTreeMap<String, Vec<OrderStatus>>,
    timestamps: BTreeMap<String, String>,
    guards: Vec<(OrderStatus, OrderStatus, BTreeMap<String, Value>, bool)>,
}

fn vectors() -> serde_json::Result<Vectors> {
    serde_json::from_str(include_str!(
        "../../../spec/order-lifecycle/vectors/moves.json"
    ))
}

fn check(
    from: OrderStatus,
    to: OrderStatus,
    context: OrderTransitionContext,
    expected: bool,
    timestamps: &BTreeMap<String, String>,
) -> serde_json::Result<()> {
    assert_eq!(can_transition_order(from, to, context), expected);
    let result = plan_order_transition(from, to, context);
    if expected {
        let mut plan = json!({"status":to});
        let key: String = serde_json::from_value(plan["status"].clone())?;
        if let Some(field) = timestamps.get(&key) {
            plan["timestampField"] = json!(field);
        }
        assert_eq!(serde_json::to_value(result.ok())?, plan);
    } else {
        let denied = TransitionDenied { from, to };
        assert_eq!(result, Err(denied));
        assert_eq!(denied.code(), "ORDER_STATUS_TRANSITION_INVALID");
    }
    Ok(())
}

#[test]
fn check_every_pair_and_successor_order() -> serde_json::Result<()> {
    let v = vectors()?;
    let context = serde_json::from_value(v.baseline)?;
    assert_eq!(v.successors.len(), 8);
    for (name, options) in &v.successors {
        let from = serde_json::from_value(json!(name))?;
        assert_eq!(order_successors(from), options);
        for target in v.successors.keys() {
            let to = serde_json::from_value(json!(target))?;
            check(from, to, context, options.contains(&to), &v.timestamps)?;
        }
    }
    Ok(())
}

#[test]
fn check_every_guard() -> serde_json::Result<()> {
    let v = vectors()?;
    assert_eq!(v.guards.len(), 36);
    for (from, to, changes, expected) in v.guards {
        let mut facts = v.baseline.clone();
        for (field, value) in changes {
            facts[field] = value;
        }
        check(
            from,
            to,
            serde_json::from_value(facts)?,
            expected,
            &v.timestamps,
        )?;
    }
    Ok(())
}

#[test]
fn malformed_facts_fail_during_decoding() -> serde_json::Result<()> {
    let baseline = vectors()?.baseline;
    for field in [
        "actor",
        "paymentStatus",
        "fulfillmentStatus",
        "hasCapture",
        "hasShipped",
        "isSettled",
        "hasOpenApproval",
    ] {
        let mut facts = baseline.clone();
        facts[field] = json!("false");
        assert!(serde_json::from_value::<OrderTransitionContext>(facts.clone()).is_err());
        if let Value::Object(ref mut map) = facts {
            map.remove(field);
        }
        assert!(serde_json::from_value::<OrderTransitionContext>(facts).is_err());
    }
    assert!(serde_json::from_value::<OrderStatus>(json!("draft")).is_err());
    Ok(())
}

#[test]
fn require_named_facts() {
    let positional = json!([
        "SYSTEM",
        "NOT_PAID",
        "NOT_FULFILLED",
        false,
        false,
        true,
        false
    ]);
    assert!(serde_json::from_value::<OrderTransitionContext>(positional).is_err());
}

#[test]
fn require_string_labels() {
    for label in [
        json!({"DRAFT":null}),
        json!(["DRAFT"]),
        json!(0),
        Value::Null,
    ] {
        assert!(serde_json::from_value::<OrderStatus>(label).is_err());
    }
}

#[test]
fn named_facts_round_trip_without_host_metadata() -> serde_json::Result<()> {
    let expected = vectors()?.baseline;
    let mut facts = expected.clone();
    facts["extra"] = json!(false);
    let decoded: OrderTransitionContext = serde_json::from_value(facts.clone())?;
    assert_eq!(serde_json::to_value(decoded)?, expected);
    facts["actor"] = json!({"STAFF":null});
    assert!(serde_json::from_value::<OrderTransitionContext>(facts).is_err());
    Ok(())
}
