// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_travel_estimate::{EstimateError, TravelPolicy};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Case {
    id: String,
    distance_mm: u64,
    speed_meters_per_hour: u32,
    detour_permille: u32,
    min_seconds: u32,
    max_seconds: u32,
    seconds: Option<u32>,
}

#[test]
fn shared_estimates() -> Result<(), serde_json::Error> {
    let rows: Vec<Case> = serde_json::from_str(include_str!(
        "../../../spec/travel-estimate/vectors/estimates.json"
    ))?;
    assert_eq!(rows.len(), 30);
    for case in rows {
        let policy = TravelPolicy {
            speed_meters_per_hour: case.speed_meters_per_hour,
            detour_permille: case.detour_permille,
            min_seconds: case.min_seconds,
            max_seconds: case.max_seconds,
        };
        let expected = case.seconds.ok_or(if case.distance_mm >= 1 << 53 {
            EstimateError::InvalidDistance
        } else {
            EstimateError::InvalidPolicy
        });
        assert_eq!(
            policy.estimate_seconds(case.distance_mm),
            expected,
            "{}",
            case.id
        );
    }
    Ok(())
}
