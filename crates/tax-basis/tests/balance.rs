// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_tax_basis::{TaxError, TaxShareBalance, TaxUnitShare, balance_tax_shares};
use num_bigint::BigInt;
use serde::Deserialize;

#[derive(Deserialize)]
struct Input {
    total: String,
    shares: Vec<TaxUnitShare>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    #[serde(flatten)]
    input: Input,
    #[serde(flatten)]
    expected: TaxShareBalance,
}

#[derive(Deserialize)]
struct Vectors {
    cases: Vec<Case>,
    invalid: Vec<Input>,
}

#[test]
fn shared_balance_examples() -> Result<(), Box<dyn std::error::Error>> {
    let v: Vectors =
        serde_json::from_str(include_str!("../../../spec/tax-basis/vectors/balance.json"))?;
    assert_eq!(v.cases.len(), 26);
    assert_eq!(v.invalid.len(), 14);
    for case in v.cases {
        let input = case.input;
        let result = balance_tax_shares(&input.total, &input.shares)?;
        assert_eq!(result, case.expected, "{}", case.name);
        let mut sum: BigInt = result.unassigned.parse()?;
        for part in result.parts {
            sum += part.parse::<BigInt>()?;
        }
        assert_eq!(sum.to_string(), input.total);
    }
    for input in v.invalid {
        assert_eq!(
            balance_tax_shares(&input.total, &input.shares),
            Err(TaxError::InvalidInput)
        );
    }
    Ok(())
}
