// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_money::{BigInt, Decimal};
use std::cmp::Ordering;

type Answer = Result<Decimal, &'static str>;

#[derive(Clone, Copy)]
pub(crate) enum Rounding {
    HalfAway,
    Ceiling,
    Floor,
}

pub(crate) fn integer(n: i64) -> Answer {
    units(n.into(), 0)
}
pub(crate) fn units(n: BigInt, scale: u32) -> Answer {
    Decimal::from_units(n, scale)
        .map(|d| d.normalized())
        .map_err(|_| "NUMBER_OVERFLOW")
}

/// Discard insignificant zeroes before enforcing the per-side limits or allocating a BigInt.
pub(crate) fn parse(text: &str) -> Option<Decimal> {
    let text = text.trim_matches(|c: char| c == '\u{feff}' || (c.is_whitespace() && c != '\u{85}'));
    let unsigned = text.strip_prefix(['+', '-']).unwrap_or(text);
    let (whole, frac) = match unsigned.split_once('.') {
        Some((_, "")) => return None,
        Some(pair) => pair,
        None => (unsigned, ""),
    };
    if whole.is_empty()
        || !whole
            .bytes()
            .chain(frac.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let whole = whole.trim_start_matches('0');
    let frac = frac.trim_end_matches('0');
    if whole.len() > 30 || frac.len() > 18 {
        return None;
    }
    let digits = format!("0{whole}{frac}").parse::<BigInt>().ok()?;
    units(
        if text.starts_with('-') {
            -digits
        } else {
            digits
        },
        frac.len() as u32,
    )
    .ok()
}

pub(crate) fn as_integer(d: &Decimal) -> Result<i64, &'static str> {
    let n = i64::try_from(d.units_at(0).map_err(|_| "INVALID_ARGUMENT")?)
        .map_err(|_| "INVALID_ARGUMENT")?;
    if n.unsigned_abs() > 9_007_199_254_740_991 {
        return Err("INVALID_ARGUMENT");
    }
    Ok(n)
}

pub(crate) fn product(a: &Decimal, b: &Decimal) -> Answer {
    a.multiply(b).map_err(|_| "NUMBER_OVERFLOW")
}

pub(crate) fn divide(a: &Decimal, b: &Decimal, scale: u32, rounding: Rounding) -> Answer {
    let mut quotient = a.divide_units(b, scale).map_err(|_| "DIVISION_BY_ZERO")?;
    let ten = BigInt::from(10);
    let numerator = a.units() * ten.pow(b.scale() + scale);
    let denominator = b.units() * ten.pow(a.scale());
    let remainder = numerator % &denominator;
    if remainder != BigInt::from(0) {
        let positive = a.units().sign() == b.units().sign();
        let bump = match rounding {
            Rounding::Ceiling => positive,
            Rounding::Floor => !positive,
            Rounding::HalfAway => remainder.magnitude() * 2u8 >= *denominator.magnitude(),
        };
        if bump {
            quotient += if positive { 1 } else { -1 };
        }
    }
    units(quotient, scale)
}

pub(crate) fn fit(d: Decimal) -> Answer {
    let value = if d.scale() > 18 {
        divide(&d, &integer(1)?, 18, Rounding::HalfAway)?
    } else {
        d.normalized()
    };
    if value.units().magnitude().to_str_radix(10).len() > 30 + value.scale() as usize {
        return Err("NUMBER_OVERFLOW");
    }
    Ok(value)
}

pub(crate) fn round(d: &Decimal, step: &Decimal, how: Rounding) -> Answer {
    if step.compare(&integer(0)?) != Ordering::Greater {
        return Err("INVALID_ARGUMENT");
    }
    fit(product(&divide(d, step, 0, how)?, step)?)
}
