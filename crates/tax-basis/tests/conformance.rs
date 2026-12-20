// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_tax_basis::{
    AmountType, TaxBasis, TaxError, TaxLineInput, assess_tax_parts, calculation_basis_of,
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Flags {
    #[serde(rename = "amountType")]
    kind: Option<AmountType>,
    #[serde(rename = "isCompound")]
    compound: Option<bool>,
    expected: TaxBasis,
}

#[derive(Deserialize)]
struct Success {
    name: String,
    input: TaxLineInput,
    expected: Value,
}

#[derive(Deserialize)]
struct Failure {
    name: String,
    input: Value,
    code: String,
}

#[derive(Deserialize)]
struct Vectors {
    basis: Vec<Flags>,
    cases: Vec<Success>,
    errors: Vec<Failure>,
}

#[test]
fn shared_vectors() -> Result<(), Box<dyn std::error::Error>> {
    let rows: Vectors =
        serde_json::from_str(include_str!("../../../spec/tax-basis/vectors/parts.json"))?;
    assert_eq!(
        (rows.basis.len(), rows.cases.len(), rows.errors.len()),
        (6, 14, 16)
    );
    for flags in rows.basis {
        assert_eq!(
            calculation_basis_of(flags.kind, flags.compound),
            flags.expected
        );
    }
    for case in rows.cases {
        let quoted = assess_tax_parts(&case.input)?;
        assert_eq!(
            serde_json::to_value(&quoted)?,
            case.expected,
            "{}",
            case.name
        );
        let copy = serde_json::from_value(serde_json::to_value(&case.input)?)?;
        assert_eq!(case.input, copy);
        assert_eq!(quoted, assess_tax_parts(&copy)?);
    }
    for case in rows.errors {
        let outcome = serde_json::from_value(case.input)
            .map_err(|_| TaxError::InvalidInput)
            .and_then(|line| assess_tax_parts(&line));
        assert_eq!(
            outcome.err().map(TaxError::code),
            Some(case.code.as_str()),
            "{}",
            case.name
        );
    }
    Ok(())
}

#[test]
fn exact_amount_syntax() -> Result<(), Box<dyn std::error::Error>> {
    let mut line: TaxLineInput = serde_json::from_value(json!({
        "net":"0", "currency":"USD", "decimals":2, "quantity":"1","parts":[]
    }))?;
    for text in [
        "1.",
        "+1",
        "1.1.1",
        " 1",
        "0.01\n",
        "０",
        "1e2",
        ".1",
        "-",
        "123456789012345",
        "123.0000000",
    ] {
        line.net = text.to_owned();
        assert_eq!(
            assess_tax_parts(&line),
            Err(TaxError::InvalidInput),
            "{text}"
        );
    }
    Ok(())
}

#[test]
fn compound_on_rounded_cents() -> Result<(), Box<dyn std::error::Error>> {
    let part = json!({"amountType":"PERCENT","rate":"0.125","factorPercent":"100","baseFactor":"1","isCompound":true});
    let display = |cents: u32| format!("{}.{:02}0000", cents / 100, cents % 100);
    for cents in 1..=64 {
        let line = serde_json::from_value(json!({
            "net":display(cents),"currency":"USD","decimals":2,"quantity":"1","parts":vec![part.clone();4]
        }))?;
        let result = assess_tax_parts(&line)?;
        assert_eq!(result.parts.len(), 4);
        let mut running = cents;
        for posted in result.parts {
            let charge = (running + 4) / 8;
            assert_eq!(posted.base_amount, display(running));
            assert_eq!(posted.amount, display(charge));
            running += charge;
        }
        assert_eq!(result.tax_amount, display(running - cents));
    }
    Ok(())
}
