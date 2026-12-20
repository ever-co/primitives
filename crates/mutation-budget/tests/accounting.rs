// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_errors::{DomainError, ErrorDetail};
use ever_mutation_budget::{Allocation, BudgetFailure, MutationBudget};
use serde_json::{Value, json};

fn range(grant: Allocation) -> Value {
    json!([grant.start(), grant.grant(), grant.end()])
}

#[test]
fn accounting_contract() -> Result<(), Box<dyn std::error::Error>> {
    let rows: Vec<Value> = serde_json::from_str(include_str!(
        "../../../spec/mutation-budget/vectors/accounting.json"
    ))?;
    assert_eq!(rows.len(), 10);
    for row in rows {
        let total: i128 = serde_json::from_value(row["total"].clone())?;
        let initial = MutationBudget::new(total);
        if let Some(code) = row["error"].as_str() {
            assert_eq!(
                initial.err().ok_or("expected invalid total")?.code(),
                format!("MUTATION_BUDGET_{code}")
            );
            continue;
        }
        let mut budget = initial?;
        for step in row["steps"].as_array().ok_or("steps")? {
            let input = &step[1];
            let expected = &step[2];
            let allocated: i128 = serde_json::from_value(step[3].clone())?;
            let result: Result<Value, BudgetFailure> = match step[0].as_str() {
                Some("allocate") => budget
                    .allocate(serde_json::from_value(input.clone())?)
                    .map(range),
                Some("split") => budget
                    .split(serde_json::from_value(input.clone())?)
                    .map(|shares| Value::Array(shares.into_iter().map(range).collect())),
                Some("plan") => {
                    let grants: Vec<i128> = serde_json::from_value(input.clone())?;
                    Ok(json!([
                        budget.fits(&grants),
                        budget.shortfall_for(&grants).to_string()
                    ]))
                }
                _ => return Err("unrecognized operation".into()),
            };
            if let Some(code) = expected.as_str() {
                let error = DomainError::try_from(result.err().ok_or("expected refusal")?)?;
                assert_eq!(error.code(), format!("MUTATION_BUDGET_{code}"));
                if code == "EXHAUSTED" {
                    let requested: i128 = serde_json::from_value(input.clone())?;
                    let remaining = total - allocated;
                    assert_eq!(error.details().len(), 5);
                    for (key, value) in [
                        ("requested", requested),
                        ("total", total),
                        ("allocated", allocated),
                        ("remaining", remaining),
                        ("shortfall", requested - remaining),
                    ] {
                        assert_eq!(
                            error.details().get(key),
                            Some(&ErrorDetail::Number(value as f64))
                        );
                    }
                } else {
                    assert!(error.details().is_empty());
                }
            } else {
                assert_eq!(&result?, expected, "{}", row["id"]);
            }
            assert_eq!(budget.snapshot(), (allocated, total - allocated));
        }
    }
    Ok(())
}
