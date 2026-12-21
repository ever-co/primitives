// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_number_series::{SeriesAction, SeriesError, SeriesInput, plan_number_series};
use serde::Deserialize;
use serde_json::{Value, from_value, json, to_value};

type Check = Result<(), Box<dyn std::error::Error>>;

#[derive(Deserialize)]
struct Case {
    name: String,
    input: Value,
    expected: Option<Value>,
    code: Option<String>,
}

fn evaluate(value: Value) -> Result<ever_number_series::SeriesPlan, SeriesError> {
    let input = from_value(value).map_err(|_| SeriesError::InvalidInput)?;
    plan_number_series(&input)
}

#[test]
fn shared_examples() -> Check {
    let rows: Vec<Case> = serde_json::from_str(include_str!(
        "../../../spec/number-series/vectors/series.json"
    ))?;
    assert_eq!(rows.len(), 43);
    for row in rows {
        match evaluate(row.input) {
            Ok(plan) => {
                assert!(row.code.is_none(), "{}", row.name);
                assert_eq!(Some(to_value(plan)?), row.expected, "{}", row.name);
            }
            Err(error) => {
                assert!(row.expected.is_none(), "{}", row.name);
                assert_eq!(Some(error.code()), row.code.as_deref(), "{}", row.name);
            }
        }
    }
    Ok(())
}

fn sample() -> Value {
    json!({"active":true,"prefix":"","padding":0,"step":1,"policy":"DAILY",
        "at":"2000-02-29T23:59:59.999Z","nextValue":0,"lastResetAt":null,"action":"allocate"})
}

#[test]
fn named_fields_and_integral_numbers() -> Check {
    let mut row = sample();
    row["nextValue"] = json!(0.0);
    row["step"] = json!(1.0);
    let input: SeriesInput = from_value(row)?;
    assert_eq!(plan_number_series(&input)?.replacement.next_value, 1);
    assert_eq!(to_value(input)?, sample());
    for malformed in [
        json!([true,"",0,1,"DAILY","2000-02-29T23:59:59.999Z",0,null,{"action":"allocate"}]),
        json!({}),
        json!(false),
        Value::Null,
    ] {
        assert_eq!(evaluate(malformed), Err(SeriesError::InvalidInput));
    }
    Ok(())
}

#[test]
fn native_callers_cannot_bypass_bounds() -> Check {
    let input: SeriesInput = from_value(sample())?;
    for malformed in [
        SeriesInput {
            next_value: u32::MAX,
            ..input.clone()
        },
        SeriesInput {
            padding: u32::MAX,
            ..input.clone()
        },
        SeriesInput {
            step: u32::MAX,
            ..input.clone()
        },
        SeriesInput {
            action: SeriesAction::Advance { target: u32::MAX },
            ..input.clone()
        },
    ] {
        assert_eq!(
            plan_number_series(&malformed),
            Err(SeriesError::InvalidInput)
        );
    }
    Ok(())
}

#[test]
fn canonical_time_and_precision() {
    for stamp in [
        "",
        "🕐🕐🕐🕐🕐🕐",
        "2024-01-01t00:00:00.000Z",
        "2024-01-01T00:00:00.000z",
        "2016-12-31T23:59:60.000Z",
        "2024-04-31T00:00:00.000Z",
        "2024-01-01T00:00:00,000Z",
    ] {
        let mut row = sample();
        row["at"] = json!(stamp);
        assert_eq!(evaluate(row), Err(SeriesError::InvalidInput), "{stamp}");
    }
}
