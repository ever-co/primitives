// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]
use std::fmt;

/// Speed, route length multiplier and inclusive duration bounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TravelPolicy {
    /// Positive whole metres per hour.
    pub speed_meters_per_hour: u32,
    /// Positive thousandths of the input distance. Use 1000 for the original distance.
    pub detour_permille: u32,
    pub min_seconds: u32,
    pub max_seconds: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EstimateError {
    InvalidDistance,
    InvalidPolicy,
}

impl fmt::Display for EstimateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidDistance => "Distance exceeds the safe integer range",
            Self::InvalidPolicy => "Invalid travel policy",
        })
    }
}

impl std::error::Error for EstimateError {}

impl TravelPolicy {
    /// Round travel time up once and clamp to whole seconds.
    pub fn estimate_seconds(self, distance_mm: u64) -> Result<u32, EstimateError> {
        if distance_mm >= 1 << 53 {
            return Err(EstimateError::InvalidDistance);
        }
        if self.speed_meters_per_hour == 0
            || self.detour_permille == 0
            || self.min_seconds > self.max_seconds
        {
            return Err(EstimateError::InvalidPolicy);
        }
        // The numerator is below 2^97 and the denominator is positive.
        let numerator = u128::from(distance_mm) * u128::from(self.detour_permille) * 3600;
        let denominator = u128::from(self.speed_meters_per_hour) * 1_000_000;
        let seconds = numerator.div_ceil(denominator);
        Ok(seconds.clamp(u128::from(self.min_seconds), u128::from(self.max_seconds)) as u32)
    }
}
