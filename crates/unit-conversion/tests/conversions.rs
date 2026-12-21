// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_unit_conversion::{ConversionError, convert_units};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Expected {
    value: String,
    exceeds_input_width: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Case {
    name: String,
    value: String,
    from_factor: String,
    to_factor: String,
    decimal_places: i32,
    expected: Option<Expected>,
    code: Option<String>,
}

#[test]
fn shared_examples() -> Result<(), Box<dyn std::error::Error>> {
    let rows: Vec<Case> = serde_json::from_str(include_str!(
        "../../../spec/unit-conversion/vectors/conversions.json"
    ))?;
    assert_eq!(rows.len(), 43);
    for row in rows {
        let result = convert_units(
            &row.value,
            &row.from_factor,
            &row.to_factor,
            row.decimal_places,
        );
        if let Some(expected) = row.expected {
            assert!(row.code.is_none(), "{}", row.name);
            let actual = result?;
            assert_eq!(actual.value, expected.value, "{}", row.name);
            assert_eq!(
                actual.exceeds_input_width, expected.exceeds_input_width,
                "{}",
                row.name
            );
        } else {
            assert!(result.is_err(), "{}", row.name);
            assert_eq!(
                result.err().map(ConversionError::code),
                row.code.as_deref(),
                "{}",
                row.name
            );
        }
    }
    Ok(())
}

#[test]
fn negative_results_mirror_positive_magnitudes() -> Result<(), ConversionError> {
    for scale in 0..=6 {
        for denominator in 1..=31 {
            let target = denominator.to_string();
            let pos = convert_units("7.125", "12", &target, scale)?;
            let neg = convert_units("-7.125", "12", &target, scale)?;
            assert_eq!(neg.value, format!("-{}", pos.value));
            assert_eq!(neg.exceeds_input_width, pos.exceeds_input_width);
        }
    }
    Ok(())
}
