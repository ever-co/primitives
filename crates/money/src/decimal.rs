// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::{BigInt, MAX_INTEGER_DIGITS, MoneyError, WORKING_SCALE};
use num_bigint::Sign;
use std::{cmp::Ordering, fmt, str::FromStr};

const MAX_SCALE: u32 = 4096;

pub(crate) fn trim(value: &str) -> &str {
    value.trim_matches(|c: char| c == '\u{feff}' || (c.is_whitespace() && c != '\u{0085}'))
}

fn parts(value: &str) -> Option<(&str, &str)> {
    let (whole, fraction) = match value.split_once('.') {
        Some((_, "")) => return None,
        Some(pair) => pair,
        None => (value, ""),
    };
    if whole.is_empty()
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return None;
    }
    Some((whole, fraction))
}

#[must_use]
pub fn is_valid_decimal_string(value: &str) -> bool {
    let text = trim(value);
    parts(text.strip_prefix('-').unwrap_or(text)).is_some_and(|(whole, frac)| {
        whole.len() <= MAX_INTEGER_DIGITS && frac.len() <= WORKING_SCALE as usize
    })
}

pub(crate) fn pow10(n: u32) -> BigInt {
    BigInt::from(10).pow(n)
}

/// Exact integer units with a preserved scale. Use compare for numeric comparison.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Decimal {
    pub(crate) units: BigInt,
    pub(crate) scale: u32,
}

impl FromStr for Decimal {
    type Err = MoneyError;
    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        let text = trim(raw);
        let unsigned = text.strip_prefix(['+', '-']).unwrap_or(text);
        let (whole, frac) = parts(unsigned).ok_or(MoneyError::InvalidDecimal)?;
        let scale = u32::try_from(frac.len()).map_err(|_| MoneyError::InvalidScale)?;
        if scale > MAX_SCALE {
            return Err(MoneyError::InvalidScale);
        }
        let units = format!("{whole}{frac}")
            .parse::<BigInt>()
            .map_err(|_| MoneyError::InvalidDecimal)?;
        Ok(Self {
            units: if text.starts_with('-') { -units } else { units },
            scale,
        })
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let scale = self.scale as usize;
        if scale == 0 {
            return write!(f, "{}", self.units);
        }
        if self.units.sign() == Sign::Minus {
            f.write_str("-")?;
        }
        let digits = format!("{:0width$}", self.units.magnitude(), width = scale + 1);
        let (whole, frac) = digits.split_at(digits.len() - scale);
        write!(f, "{whole}.{frac}")
    }
}

impl Decimal {
    pub fn from_units(units: BigInt, scale: u32) -> Result<Self, MoneyError> {
        if scale > MAX_SCALE {
            return Err(MoneyError::InvalidScale);
        }
        Ok(Self { units, scale })
    }

    pub fn units(&self) -> &BigInt {
        &self.units
    }
    pub fn scale(&self) -> u32 {
        self.scale
    }
    #[must_use]
    pub fn normalized(&self) -> Self {
        let mut result = self.clone();
        if result.units == BigInt::from(0) {
            result.scale = 0;
            return result;
        }
        while result.scale > 0 && &result.units % 10 == BigInt::from(0) {
            result.units /= 10;
            result.scale -= 1;
        }
        result
    }

    fn aligned(&self, other: &Self) -> (BigInt, BigInt, u32) {
        let scale = self.scale.max(other.scale);
        (
            &self.units * pow10(scale - self.scale),
            &other.units * pow10(scale - other.scale),
            scale,
        )
    }

    pub fn compare(&self, other: &Self) -> Ordering {
        let (left, right, _) = self.aligned(other);
        left.cmp(&right)
    }

    #[must_use]
    pub fn add(&self, other: &Self) -> Self {
        let (left, right, scale) = self.aligned(other);
        Self {
            units: left + right,
            scale,
        }
    }

    #[must_use]
    pub fn subtract(&self, other: &Self) -> Self {
        let (left, right, scale) = self.aligned(other);
        Self {
            units: left - right,
            scale,
        }
    }

    pub fn multiply(&self, other: &Self) -> Result<Self, MoneyError> {
        Self::from_units(&self.units * &other.units, self.scale + other.scale)
    }

    /// Return the scaled integer quotient, truncating toward zero.
    pub fn divide_units(&self, other: &Self, scale: u32) -> Result<BigInt, MoneyError> {
        if other.units == BigInt::from(0) {
            return Err(MoneyError::DivisionByZero);
        }
        if scale > MAX_SCALE {
            return Err(MoneyError::InvalidScale);
        }
        let numerator_scale = scale + other.scale;
        if numerator_scale >= self.scale {
            Ok((&self.units * pow10(numerator_scale - self.scale)) / &other.units)
        } else {
            Ok(&self.units / (&other.units * pow10(self.scale - numerator_scale)))
        }
    }

    pub fn units_at(&self, scale: u32) -> Result<BigInt, MoneyError> {
        if scale > MAX_SCALE {
            return Err(MoneyError::InvalidScale);
        }
        if scale >= self.scale {
            return Ok(&self.units * pow10(scale - self.scale));
        }
        let drop = pow10(self.scale - scale);
        if &self.units % &drop != BigInt::from(0) {
            return Err(MoneyError::ScaleLoss);
        }
        Ok(&self.units / drop)
    }
}
