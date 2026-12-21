// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use ever_money::{BigInt, Decimal};
use std::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnitConversion {
    pub value: String,
    /// Rounding required a fifteenth integer digit.
    pub exceeds_input_width: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConversionError {
    InvalidQuantity,
    InvalidSourceFactor,
    InvalidTargetFactor,
    InvalidScale,
    Overflow,
}

impl ConversionError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidQuantity => "UNIT_INVALID_QUANTITY",
            Self::InvalidSourceFactor => "UNIT_INVALID_SOURCE_FACTOR",
            Self::InvalidTargetFactor => "UNIT_INVALID_TARGET_FACTOR",
            Self::InvalidScale => "UNIT_INVALID_SCALE",
            Self::Overflow => "UNIT_CONVERSION_OVERFLOW",
        }
    }
}

impl fmt::Display for ConversionError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for ConversionError {}

fn parse(value: &str, error: ConversionError) -> Result<Decimal, ConversionError> {
    let signed = error == ConversionError::InvalidQuantity;
    let width = if signed { 14 } else { 12 };
    if value.len() > width + 13 + usize::from(signed) {
        return Err(error);
    }
    let digits = if signed {
        value.strip_prefix('-').unwrap_or(value)
    } else {
        value
    };
    let (whole, fraction) = match digits.split_once('.') {
        Some((_, "")) => return Err(error),
        Some(parts) => parts,
        None => (digits, ""),
    };
    if whole.is_empty()
        || whole.len() > width
        || fraction.len() > 12
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return Err(error);
    }
    let parsed = value.parse::<Decimal>().map_err(|_| error)?;
    if !signed && parsed.units() == &BigInt::from(0) {
        return Err(error);
    }
    Ok(parsed)
}

/// Apply factors within a unit family and round ties away from zero at the target scale.
pub fn convert_units(
    value: &str,
    from_factor: &str,
    to_factor: &str,
    decimal_places: i32,
) -> Result<UnitConversion, ConversionError> {
    use ConversionError::*;
    let quantity = parse(value, InvalidQuantity)?;
    let source = parse(from_factor, InvalidSourceFactor)?;
    let target = parse(to_factor, InvalidTargetFactor)?;
    if !(0..=6).contains(&decimal_places) {
        return Err(InvalidScale);
    }
    let scale = decimal_places as u32;
    // Keep one extra digit. Truncation toward zero preserves the half-unit boundary.
    let extended = quantity
        .multiply(&source)
        .and_then(|p| p.divide_units(&target, scale + 1))
        .map_err(|_| Overflow)?;
    let negative = extended < BigInt::from(0);
    let magnitude = if negative { -extended } else { extended };
    let limit = BigInt::from(10).pow(14 + scale);
    if magnitude >= &limit * 10u8 {
        return Err(Overflow);
    }
    let rounded = (magnitude + 5u8) / 10u8;
    let exceeds_input_width = rounded >= limit;
    let units = if negative { -rounded } else { rounded };
    let result = Decimal::from_units(units, scale).map_err(|_| Overflow)?;
    Ok(UnitConversion {
        value: result.normalized().to_string(),
        exceeds_input_width,
    })
}
