// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_cart_totals::{CartTotals, CartTotalsInput, assert_cart_totals, calculate_cart_totals};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Success {
    name: String,
    input: CartTotalsInput,
    expected: Value,
}
#[derive(Deserialize)]
struct Refusal {
    name: String,
    input: CartTotalsInput,
    code: String,
}
#[derive(Deserialize)]
struct Mismatch {
    name: String,
    snapshot: CartTotals,
    code: String,
}
#[derive(Deserialize)]
struct Vectors {
    cases: Vec<Success>,
    errors: Vec<Refusal>,
    mismatches: Vec<Mismatch>,
}

fn vectors() -> serde_json::Result<Vectors> {
    serde_json::from_str(include_str!(
        "../../../spec/cart-totals/vectors/totals.json"
    ))
}

#[test]
fn post_and_reconcile() -> Result<(), Box<dyn std::error::Error>> {
    let rows = vectors()?.cases;
    assert_eq!(rows.len(), 18);
    for case in rows {
        let totals = calculate_cart_totals(&case.input)?;
        assert_eq!(
            serde_json::to_value(&totals)?,
            case.expected,
            "{}",
            case.name
        );
        let wire: CartTotals = serde_json::from_value(case.expected)?;
        assert_cart_totals(&wire)?;
        let mut reordered = case.input;
        reordered.lines.reverse();
        reordered.line_adjustments.reverse();
        reordered.shipping_methods.reverse();
        reordered.shipping_adjustments.reverse();
        reordered.line_tax_lines.reverse();
        reordered.shipping_tax_lines.reverse();
        if let Some(rows) = &mut reordered.transactions {
            rows.reverse();
        }
        assert_eq!(calculate_cart_totals(&reordered)?, totals, "{}", case.name);
    }
    Ok(())
}

#[test]
fn invalid_inputs_and_inconsistent_postings() -> serde_json::Result<()> {
    let rows = vectors()?;
    assert_eq!(rows.errors.len(), 20);
    assert_eq!(rows.mismatches.len(), 16);
    for case in rows.errors {
        assert_eq!(
            calculate_cart_totals(&case.input).err().map(|e| e.code()),
            Some(case.code.as_str()),
            "{}",
            case.name
        );
    }
    for case in rows.mismatches {
        assert_eq!(
            assert_cart_totals(&case.snapshot).err().map(|e| e.code()),
            Some(case.code.as_str()),
            "{}",
            case.name
        );
    }
    Ok(())
}

#[test]
fn reject_positional_fields_numeric_amounts_and_null_ledgers() -> serde_json::Result<()> {
    let rows = vectors()?;
    let input = serde_json::to_value(&rows.cases[1].input)?;
    for (field, invalid) in [
        ("lines", json!([["i", "1.5", "19.99", false]])),
        ("lineTaxLines", json!([["i", "1"]])),
        (
            "lineAdjustments",
            json!([{"ownerId":"i","amount":"2","netAmount":null}]),
        ),
        ("lineAdjustments", json!([{"ownerId":"i","amount":2}])),
        ("transactions", json!([["CAPTURE", "1"]])),
        ("transactions", Value::Null),
        ("creditLines", Value::Null),
        ("documentAdjustments", Value::Null),
        ("currencyDecimals", json!(0.1)),
    ] {
        let mut changed = input.clone();
        changed[field] = invalid;
        assert!(
            serde_json::from_value::<CartTotalsInput>(changed).is_err(),
            "{field}"
        );
    }
    let mut snapshot = rows.cases[0].expected.clone();
    snapshot["paidTotal"] = Value::Null;
    assert!(serde_json::from_value::<CartTotals>(snapshot).is_err());
    let positional = json!(["USD", 2, [], [], [], [], [], []]);
    assert!(serde_json::from_value::<CartTotalsInput>(positional).is_err());
    Ok(())
}

#[test]
fn integer_reference_across_precisions() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = vectors()?.cases.remove(0).input;
    input.credit_lines = Some(vec!["1".into()]);
    input.lines.push(ever_cart_totals::CartPriceLine {
        id: "test".into(),
        quantity: "1".into(),
        unit_price: "0.125".into(),
        is_tax_inclusive: false,
    });
    let micro = |s: &str| s.replace('.', "").parse::<i64>();
    for precision in 0..=6 {
        let step = 10i64.pow(6 - precision);
        input.currency_decimals = precision as i32;
        for n in -55i64..=55 {
            input.lines[0].quantity = n.to_string();
            let rounded = n.signum() * ((n.abs() * 125000 + step / 2) / step) * step;
            let totals = calculate_cart_totals(&input)?;
            assert_eq!(micro(&totals.grand_total)?, rounded);
            assert_eq!(
                micro(
                    totals
                        .outstanding_total
                        .as_deref()
                        .ok_or("missing balance")?
                )?,
                rounded - 1000000
            );
        }
    }
    Ok(())
}

#[test]
fn aggregate_before_applying_the_storage_limit() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = vectors()?.cases.remove(0).input;
    input.line_tax_lines = ["99999999999999", "1", "-1"]
        .into_iter()
        .map(|v| ever_cart_totals::CartTaxLine {
            owner_id: "i".into(),
            amount: v.into(),
        })
        .collect();
    assert_eq!(
        calculate_cart_totals(&input)?.grand_total,
        "99999999999999.000000"
    );
    Ok(())
}
