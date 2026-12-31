// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use num_bigint::{BigInt, Sign};
use serde::Serialize;
use std::fmt;

const SCALE: u32 = 1_000_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Capacity<'a> {
    pub quantity: &'a str,
    pub unit_declared: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CapacityCheck {
    NotSet {
        requested: String,
    },
    UnitUndeclared {
        requested: String,
        capacity: String,
    },
    Within {
        requested: String,
        capacity: String,
        converted: String,
        remaining: String,
    },
    Exceeded {
        requested: String,
        capacity: String,
        converted: String,
        remaining: String,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CapacityError {
    InvalidRequest,
    InvalidCapacity,
    InvalidFactor,
}

impl CapacityError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidRequest => "BIN_INVALID_REQUEST",
            Self::InvalidCapacity => "BIN_INVALID_CAPACITY",
            Self::InvalidFactor => "BIN_INVALID_FACTOR",
        }
    }
}

impl fmt::Display for CapacityError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for CapacityError {}

fn units(text: &str, error: CapacityError) -> Result<BigInt, CapacityError> {
    if text.len() > 28 {
        return Err(error);
    }
    let digits = text.strip_prefix('-').unwrap_or(text);
    let (whole, fraction) = match digits.split_once('.') {
        Some((_, "")) => return Err(error),
        Some(parts) => parts,
        None => (digits, ""),
    };
    if whole.is_empty()
        || whole.len() > 14
        || fraction.len() > 12
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return Err(error);
    }

    // Only the product needs more than 128 bits. The operands each fit in 21 digits.
    let mut magnitude = whole.parse::<i128>().map_err(|_| error)?;
    let mut decimals = fraction.bytes();
    for _ in 0..6 {
        magnitude = magnitude * 10 + i128::from(decimals.next().unwrap_or(b'0') - b'0');
    }
    if decimals.next().is_some_and(|digit| digit >= b'5') {
        magnitude += 1;
    }
    Ok(BigInt::from(if text.starts_with('-') {
        -magnitude
    } else {
        magnitude
    }))
}

fn format_units(value: &BigInt) -> String {
    let sign = if value.sign() == Sign::Minus { "-" } else { "" };
    let magnitude = value.magnitude();
    format!("{sign}{}.{:06}", magnitude / SCALE, magnitude % SCALE)
}

/// Check a signed request. The factor is capacity units per requested unit.
pub fn check_bin_capacity(
    requested: &str,
    capacity: Option<Capacity<'_>>,
    factor: Option<&str>,
) -> Result<CapacityCheck, CapacityError> {
    let amount = units(requested, CapacityError::InvalidRequest)?;
    let requested = format_units(&amount);
    let Some(limit) = capacity else {
        return Ok(CapacityCheck::NotSet { requested });
    };
    let maximum = units(limit.quantity, CapacityError::InvalidCapacity)?;
    let capacity = format_units(&maximum);
    if !limit.unit_declared {
        return Ok(CapacityCheck::UnitUndeclared {
            requested,
            capacity,
        });
    }

    let product = amount * units(factor.unwrap_or("1"), CapacityError::InvalidFactor)?;
    let adjustment = if product.sign() == Sign::Minus {
        -i64::from(SCALE / 2)
    } else {
        i64::from(SCALE / 2)
    };
    let converted = (product + adjustment) / SCALE;
    let remaining = &maximum - &converted;
    let converted = format_units(&converted);
    if remaining.sign() == Sign::Minus {
        Ok(CapacityCheck::Exceeded {
            requested,
            capacity,
            converted,
            remaining: format_units(&remaining),
        })
    } else {
        Ok(CapacityCheck::Within {
            requested,
            capacity,
            converted,
            remaining: format_units(&remaining),
        })
    }
}
