// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_payment_collection::{
    PaymentCollectionChange, PaymentCollectionSnapshot, derive_payment_collection_status,
    payment_collection_has_activity, plan_payment_collection_change,
};
use serde_json::{Value, from_value, json, to_value};

fn input(
    base: &Value,
    fields: &Value,
) -> Result<PaymentCollectionSnapshot, Box<dyn std::error::Error>> {
    let mut value = base.clone();
    for (name, field) in fields.as_object().ok_or("missing fields")? {
        value[name] = field.clone();
    }
    Ok(from_value(value)?)
}

#[test]
fn shared_examples() -> Result<(), Box<dyn std::error::Error>> {
    let v: Value = serde_json::from_str(include_str!(
        "../../../spec/payment-collection/vectors/collection.json"
    ))?;
    for row in v["states"].as_array().ok_or("missing states")? {
        let collection = input(&v["base"], &row["snapshot"])?;
        assert_eq!(
            to_value(derive_payment_collection_status(&collection)?)?,
            row["status"],
            "{row}"
        );
        assert_eq!(
            payment_collection_has_activity(&collection)?,
            row["active"],
            "{row}"
        );
    }
    for row in v["changes"].as_array().ok_or("missing changes")? {
        let collection = input(&v["base"], &row["snapshot"])?;
        let change = from_value(row["change"].clone())?;
        match plan_payment_collection_change(&collection, &change) {
            Ok(patch) => {
                assert!(row.get("patch").is_some(), "{row}");
                assert_eq!(to_value(&patch)?, row["patch"], "{row}");
                if let Some(fields) = patch {
                    let updated = input(&to_value(collection)?, &to_value(&fields)?)?;
                    assert_eq!(
                        derive_payment_collection_status(&updated)?,
                        fields.status,
                        "{row}"
                    );
                }
            }
            Err(error) => assert_eq!(error.code(), row["error"], "{row}"),
        }
    }
    for row in v["invalid"].as_array().ok_or("missing refusals")? {
        let collection = input(&v["base"], row)?;
        let invalid = "PAYMENT_COLLECTION_INVALID_INPUT";
        assert_eq!(
            derive_payment_collection_status(&collection)
                .err()
                .ok_or("accepted snapshot")?
                .code(),
            invalid
        );
        assert!(payment_collection_has_activity(&collection).is_err());
        assert!(
            plan_payment_collection_change(&collection, &PaymentCollectionChange::Await {})
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn reject_malformed_changes() {
    for value in [
        json!({"kind":"AWAIT","amount":"0"}),
        json!({"kind":"FAIL","extra":1}),
        json!({"kind":"AUTHORIZE","amount":42}),
        json!({"kind":"CANCEL"}),
        json!({"kind":"OTHER","amount":"1"}),
    ] {
        assert!(from_value::<PaymentCollectionChange>(value).is_err());
    }
}
