// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_order_lifecycle::{
    OrderFulfillmentFacts, OrderFulfillmentStatus, OrderPaymentFacts, OrderPaymentStatus,
    derive_order_fulfillment_status, derive_order_payment_status,
};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::error::Error;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Vectors {
    payment: Value,
    fulfillment: Value,
    payments: Vec<(Value, OrderPaymentStatus)>,
    fulfillments: Vec<(Value, OrderFulfillmentStatus)>,
    invalid_decimals: Vec<String>,
}

fn vectors() -> Result<Vectors, serde_json::Error> {
    serde_json::from_str(include_str!(
        "../../../spec/order-lifecycle/vectors/statuses.json"
    ))
}

fn overlay<T: DeserializeOwned>(base: &Value, changes: &Value) -> Result<T, Box<dyn Error>> {
    let mut input = base.clone();
    for (field, value) in changes.as_object().ok_or("expected an object")? {
        input[field] = value.clone();
    }
    Ok(serde_json::from_value(input)?)
}

#[test]
fn classify_exact_totals() -> Result<(), Box<dyn Error>> {
    let cases = vectors()?;
    for (changes, status) in cases.payments {
        let facts = overlay(&cases.payment, &changes)?;
        assert_eq!(derive_order_payment_status(&facts)?, status, "{changes}");
    }
    for (changes, status) in cases.fulfillments {
        let facts = overlay(&cases.fulfillment, &changes)?;
        assert_eq!(
            derive_order_fulfillment_status(&facts)?,
            status,
            "{changes}"
        );
    }
    Ok(())
}

fn check_shape<T: DeserializeOwned>(base: &Value) -> Result<(), Box<dyn Error>> {
    let fields = base.as_object().ok_or("expected facts")?;
    let sequence: Vec<_> = fields.values().collect();
    assert!(serde_json::from_value::<T>(json!(sequence)).is_err());
    for name in fields.keys() {
        let mut missing = fields.clone();
        missing.remove(name);
        assert!(serde_json::from_value::<T>(Value::Object(missing)).is_err());
        for v in [Value::Null, json!(1), json!([])] {
            let mut input = base.clone();
            input[name] = v;
            assert!(serde_json::from_value::<T>(input).is_err());
        }
    }
    Ok(())
}

#[test]
fn require_named_facts() -> Result<(), Box<dyn Error>> {
    let cases = vectors()?;
    check_shape::<OrderPaymentFacts>(&cases.payment)?;
    check_shape::<OrderFulfillmentFacts>(&cases.fulfillment)?;
    Ok(())
}

#[test]
fn reject_invalid_decimals_even_on_cancellation() -> Result<(), Box<dyn Error>> {
    let cases = vectors()?;
    for value in cases.invalid_decimals {
        for field in [
            "grandTotal",
            "creditTotal",
            "authorized",
            "voided",
            "captured",
            "refunded",
        ] {
            let facts = overlay(
                &cases.payment,
                &json!({"orderStatus":"CANCELED", (field):value}),
            )?;
            let err = derive_order_payment_status(&facts)
                .err()
                .ok_or("accepted invalid amount")?;
            assert_eq!(err.code(), "ORDER_INVALID_INPUT");
            assert_eq!(err.field, field);
        }
        for field in [
            "orderedQuantity",
            "writtenOffQuantity",
            "dismissedQuantity",
            "fulfilledQuantity",
            "receivedReturnQuantity",
        ] {
            let facts = overlay(
                &cases.fulfillment,
                &json!({"orderStatus":"CANCELED", (field):value}),
            )?;
            let err = derive_order_fulfillment_status(&facts)
                .err()
                .ok_or("accepted invalid quantity")?;
            assert_eq!(err.code(), "ORDER_INVALID_INPUT");
            assert_eq!(err.field, field);
        }
    }
    Ok(())
}

#[test]
fn last_portable_decimal_place() -> Result<(), Box<dyn Error>> {
    let cases = vectors()?;
    let least = format!("0.{}1", "0".repeat(4095));
    let mut payment: OrderPaymentFacts = overlay(&cases.payment, &json!({"captured":least}))?;
    let mut fulfillment: OrderFulfillmentFacts =
        overlay(&cases.fulfillment, &json!({"receivedReturnQuantity":least}))?;
    assert_eq!(
        derive_order_payment_status(&payment)?,
        OrderPaymentStatus::PartiallyCaptured
    );
    assert_eq!(
        derive_order_fulfillment_status(&fulfillment)?,
        OrderFulfillmentStatus::PartiallyReturned
    );
    payment.captured.push('0');
    fulfillment.received_return_quantity.push('0');
    assert!(derive_order_payment_status(&payment).is_err());
    assert!(derive_order_fulfillment_status(&fulfillment).is_err());
    Ok(())
}
