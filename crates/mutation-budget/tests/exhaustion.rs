// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

//! Replay the shared exhaustion cases. Each row publishes the counts a refusal reports, so a
//! runtime that invents its own `requested` for a refused split fails here instead of shipping a
//! negative shortfall.

use std::collections::BTreeMap;

use ever_errors::{DomainError, ErrorDetail};
use ever_mutation_budget::MutationBudget;
use serde_json::Value;

type Failure = Box<dyn std::error::Error>;

fn counts(json: &Value) -> Result<BTreeMap<String, f64>, Failure> {
    json.as_object()
        .ok_or("refusal details must be an object")?
        .iter()
        .map(|(name, value)| {
            let number: f64 = serde_json::from_value(value.clone())?;
            Ok((name.clone(), number))
        })
        .collect()
}

fn reported(error: &DomainError) -> Result<BTreeMap<String, f64>, Failure> {
    error
        .details()
        .iter()
        .map(|(name, value)| match value {
            ErrorDetail::Number(number) => Ok((name.clone(), *number)),
            other => Err(format!("{name} must be a number, got {other:?}").into()),
        })
        .collect()
}

#[test]
fn every_refusal_publishes_the_shared_counts() -> Result<(), Failure> {
    let rows: Vec<Value> = serde_json::from_str(include_str!(
        "../../../spec/mutation-budget/vectors/exhaustion.json"
    ))?;
    assert_eq!(rows.len(), 9);
    for row in rows {
        let id = row["id"].as_str().ok_or("id")?;
        let total: i128 = serde_json::from_value(row["total"].clone())?;
        let spend: i128 = serde_json::from_value(row["spend"].clone())?;
        let mut budget = MutationBudget::new(total)?;
        if spend > 0 {
            budget.allocate(spend)?;
        }

        let step = row["step"].as_array().ok_or("step")?;
        let operation = step[0].as_str().ok_or("operation")?;
        let input: i128 = serde_json::from_value(step[1].clone())?;
        let outcome = match operation {
            "allocate" => budget.allocate(input).map(|allocation| vec![allocation]),
            "split" => budget.split(usize::try_from(input)?),
            other => return Err(format!("{id}: unrecognized operation {other}").into()),
        };

        if row["refusal"].is_null() {
            let want = row["grants"]
                .as_array()
                .ok_or("grants")?
                .iter()
                .map(|grant| -> Result<(i128, i128), Failure> {
                    let start: i128 = serde_json::from_value(grant[0].clone())?;
                    let rows: i128 = serde_json::from_value(grant[1].clone())?;
                    Ok((start, rows))
                })
                .collect::<Result<Vec<(i128, i128)>, Failure>>()?;
            let grants = match outcome {
                Ok(grants) => grants,
                Err(failure) => {
                    return Err(format!("{id}: expected grants, got {failure:?}").into());
                }
            };
            assert_eq!(
                grants
                    .iter()
                    .map(|grant| (grant.start(), grant.grant()))
                    .collect::<Vec<_>>(),
                want,
                "{id}"
            );
        } else {
            let failure = match outcome {
                Ok(_) => return Err(format!("{id}: expected a refusal").into()),
                Err(failure) => failure,
            };
            let error = DomainError::try_from(failure)?;
            assert_eq!(
                error.code(),
                format!(
                    "MUTATION_BUDGET_{}",
                    row["refusal"]["code"].as_str().ok_or("code")?
                ),
                "{id}"
            );
            assert_eq!(
                reported(&error)?,
                counts(&row["refusal"]["details"])?,
                "{id}: published counts"
            );
        }

        let want_allocated: i128 = serde_json::from_value(row["allocatedAfter"].clone())?;
        assert_eq!(
            budget.allocated(),
            want_allocated,
            "{id}: accounting unchanged"
        );
    }
    Ok(())
}
