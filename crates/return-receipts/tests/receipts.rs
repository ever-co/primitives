// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_return_receipts::{ReturnReceiptInput, plan_return_receipt};
use serde::Deserialize;
use serde_json::{Value, from_value, json, to_value};

type Check = Result<(), Box<dyn std::error::Error>>;

#[derive(Deserialize)]
struct Case {
    name: String,
    input: ReturnReceiptInput,
    expected: Option<Value>,
    code: Option<String>,
}

#[test]
fn shared_cases() -> Check {
    let rows: Vec<Case> = serde_json::from_str(include_str!(
        "../../../spec/return-receipts/vectors/receipts.json"
    ))?;
    assert_eq!(rows.len(), 35);
    for row in rows {
        match plan_return_receipt(&row.input) {
            Ok(plan) => {
                assert!(row.code.is_none(), "{}", row.name);
                assert_eq!(Some(to_value(&plan)?), row.expected, "{}", row.name);
                let mut reversed = row.input;
                reversed.lines.reverse();
                assert_eq!(plan_return_receipt(&reversed)?, plan, "{}", row.name);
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
fn named_fields_and_string_quantities_are_required() {
    let lines = json!([{"id":"a","requested":"2","received":"0","damaged":"0"}]);
    let deliveries = json!([{"id":"a","received":"1","damaged":"0"}]);
    for malformed in [
        json!([lines, deliveries]),
        json!({"lines":[["a","2","0","0"]],"deliveries":deliveries}),
        json!({"lines":lines,"deliveries":[["a","1","0"]]}),
        json!({"lines":lines,"deliveries":[{"id":"a","received":1,"damaged":"0"}]}),
        json!({"lines":lines,"deliveries":[{"id":"a","received":"1"}]}),
        json!({"lines":null,"deliveries":deliveries}),
    ] {
        assert!(from_value::<ReturnReceiptInput>(malformed).is_err());
    }
}

#[test]
fn each_delivery_counts_only_once() -> Check {
    let mut input: ReturnReceiptInput = from_value(json!({
        "lines":[{"id":"a","requested":"2","received":"0","damaged":"0"}],
        "deliveries":[{"id":"a","received":"1.499999","damaged":"0.000001"}]
    }))?;
    let first = plan_return_receipt(&input)?;
    assert_eq!(first.outstanding, "0.500000");
    input.lines[0]
        .received
        .clone_from(&first.updates[0].received);
    input.lines[0].damaged.clone_from(&first.updates[0].damaged);
    input.deliveries[0].received = "0.5".into();
    input.deliveries[0].damaged = "0".into();
    let second = plan_return_receipt(&input)?;
    assert_eq!(second.accounted, "2.000000");
    assert_eq!(second.outstanding, "0.000000");
    Ok(())
}
