// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_receipt_value::{PartialReceipt, ReceiptValueError, receipt_value};
use serde::Deserialize;
use serde_json::{Value, from_value};

type Check = Result<(), Box<dyn std::error::Error>>;

#[derive(Deserialize)]
struct Case {
    name: String,
    input: Value,
    expected: Option<String>,
    code: Option<String>,
}

#[test]
fn shared_cases() -> Check {
    let rows: Vec<Case> = serde_json::from_str(include_str!(
        "../../../spec/receipt-value/vectors/receipts.json"
    ))?;
    assert_eq!(rows.len(), 41);
    for row in rows {
        let result = from_value::<PartialReceipt>(row.input)
            .map_err(|_| ReceiptValueError::InvalidInput)
            .and_then(|input| receipt_value(&input));
        match result {
            Ok(share) => {
                assert!(row.code.is_none(), "{}", row.name);
                assert_eq!(Some(share), row.expected, "{}", row.name);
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
fn every_partition_preserves_the_value() -> Check {
    for quantity in 1..=12_u32 {
        for value in 0..=17_u32 {
            let part = |prior: u32, received: u32| {
                receipt_value(&PartialReceipt {
                    value: value.to_string(),
                    decimals: 0,
                    quantity: quantity.to_string(),
                    received_before: prior.to_string(),
                    received: received.to_string(),
                })
            };
            for cut in 1..quantity {
                let left = part(0, cut)?.parse::<u32>()?;
                let right = part(cut, quantity - cut)?.parse::<u32>()?;
                let numerator = value * cut;
                let tie = (numerator % quantity) * 2 >= quantity;
                assert_eq!(left, numerator / quantity + u32::from(tie));
                assert_eq!(left + right, value);
            }
        }
    }
    Ok(())
}

#[test]
fn non_ascii_digits_and_padding_are_invalid() {
    for received in ["１", "2.\u{a0}", "٣.١", "0.0\n", "1.０"] {
        let result = receipt_value(&PartialReceipt {
            value: "1".into(),
            decimals: 2,
            quantity: "3".into(),
            received_before: "0".into(),
            received: received.into(),
        });
        assert_eq!(result, Err(ReceiptValueError::InvalidInput));
    }
}
