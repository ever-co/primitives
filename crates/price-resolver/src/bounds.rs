// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::{PriceError, Result};
use ever_money::{Decimal, Money, RoundingMode, STORAGE_SCALE, WORKING_SCALE};
use time::{Date, Month, OffsetDateTime, Time};

pub(crate) const DATE: PriceError = PriceError("PRICE_INVALID_DATE");
pub(crate) const DECIMAL: PriceError = PriceError("PRICE_INVALID_DECIMAL");

fn digits(s: &str) -> Result<u8> {
    if s.len() != 2 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(DATE);
    }
    s.parse().map_err(|_| DATE)
}

// Parse a four-digit date with explicit offset. Allow omitted seconds, retain up to nine fractional
// places and refuse calendar normalization, leap seconds, 24:00 and implicit time zones.
pub(crate) fn instant(raw: &str) -> Result<OffsetDateTime> {
    if !raw.is_ascii() || !(17..=35).contains(&raw.len()) {
        return Err(DATE);
    }
    let (value, offset) = if let Some(value) = raw.strip_suffix('Z') {
        (value, 0)
    } else {
        let (value, zone) = raw.split_at(raw.len() - 6);
        let sign = match &zone[..1] {
            "+" => 1,
            "-" => -1,
            _ => return Err(DATE),
        };
        let hours = digits(&zone[1..3])?;
        let minutes = digits(&zone[4..])?;
        if &zone[3..4] != ":" || hours > 23 || minutes > 59 {
            return Err(DATE);
        }
        (
            value,
            sign * (i64::from(hours) * 3600 + i64::from(minutes) * 60),
        )
    };
    if value.len() < 16
        || &value[4..5] != "-"
        || &value[7..8] != "-"
        || &value[10..11] != "T"
        || &value[13..14] != ":"
    {
        return Err(DATE);
    }
    let year = i32::from(digits(&value[..2])?) * 100 + i32::from(digits(&value[2..4])?);
    let month = Month::try_from(digits(&value[5..7])?).map_err(|_| DATE)?;
    let date = Date::from_calendar_date(year, month, digits(&value[8..10])?).map_err(|_| DATE)?;
    let (second, nanos) = if value.len() == 16 {
        (0, 0)
    } else {
        if value.len() < 19 || &value[16..17] != ":" {
            return Err(DATE);
        }
        let nanos = if value.len() == 19 {
            0
        } else {
            let frac = value[19..].strip_prefix('.').ok_or(DATE)?;
            if !(1..=9).contains(&frac.len()) || !frac.bytes().all(|b| b.is_ascii_digit()) {
                return Err(DATE);
            }
            frac.parse::<u32>().map_err(|_| DATE)? * 10u32.pow(9 - frac.len() as u32)
        };
        (digits(&value[17..19])?, nanos)
    };
    let time = Time::from_hms_nano(
        digits(&value[11..13])?,
        digits(&value[14..16])?,
        second,
        nanos,
    )
    .map_err(|_| DATE)?;
    date.with_time(time)
        .assume_utc()
        .checked_sub(time::Duration::seconds(offset))
        .ok_or(DATE)
}

pub(crate) fn canonical(at: OffsetDateTime) -> Result<String> {
    if !(0..=9999).contains(&at.year()) {
        return Err(DATE);
    }
    let digits = format!("{:09}", at.nanosecond());
    let fraction = &digits[..digits.trim_end_matches('0').len().max(3)];
    Ok(format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{fraction}Z",
        at.year(),
        u8::from(at.month()),
        at.day(),
        at.hour(),
        at.minute(),
        at.second()
    ))
}

/// Half-open interval. A missing bound is unbounded.
pub fn window_contains(start: Option<&str>, end: Option<&str>, at: &str) -> Result<bool> {
    let at = instant(at)?;
    if let Some(start) = start
        && instant(start)? > at
    {
        return Ok(false);
    }
    Ok(end.map(instant).transpose()?.is_none_or(|end| at < end))
}

pub fn periods_overlap(
    a: Option<&str>,
    b: Option<&str>,
    c: Option<&str>,
    d: Option<&str>,
) -> Result<bool> {
    let a = a.map(instant).transpose()?;
    let b = b.map(instant).transpose()?;
    let c = c.map(instant).transpose()?;
    let d = d.map(instant).transpose()?;
    Ok([(a, b), (c, d), (a, d), (c, b)]
        .iter()
        .all(|&(left, right)| left.zip(right).is_none_or(|(x, y)| x < y)))
}

pub(crate) fn decimal(raw: &str) -> Result<Decimal> {
    if !ever_money::is_valid_decimal_string(raw) {
        return Err(DECIMAL);
    }
    let d = raw.parse::<Decimal>().map_err(|_| DECIMAL)?;
    if d.scale() > STORAGE_SCALE {
        return Err(DECIMAL);
    }
    Ok(d.normalized())
}

pub(crate) fn money(raw: &str, currency: &str) -> Result<Money> {
    Money::new(&decimal(raw)?.to_string(), currency).map_err(|_| DECIMAL)
}

pub(crate) fn stored(money: &Money) -> Result<String> {
    let units = money
        .amount()
        .units_at(STORAGE_SCALE)
        .map_err(|_| DECIMAL)?;
    Ok(Decimal::from_units(units, STORAGE_SCALE)?.to_string())
}

/// Quantity ranges include both endpoints.
pub fn tier_contains(quantity: &str, min: Option<&str>, max: Option<&str>) -> Result<bool> {
    let q = decimal(quantity)?;
    if let Some(min) = min
        && q.compare(&decimal(min)?).is_lt()
    {
        return Ok(false);
    }
    Ok(max
        .map(decimal)
        .transpose()?
        .is_none_or(|max| !q.compare(&max).is_gt()))
}

pub fn tier_overlaps(
    a: Option<&str>,
    b: Option<&str>,
    c: Option<&str>,
    d: Option<&str>,
) -> Result<bool> {
    let a = a.map(decimal).transpose()?;
    let b = b.map(decimal).transpose()?;
    let c = c.map(decimal).transpose()?;
    let d = d.map(decimal).transpose()?;
    Ok([(&a, &b), (&c, &d), (&a, &d), (&c, &b)]
        .into_iter()
        .all(|(left, right)| {
            left.as_ref()
                .zip(right.as_ref())
                .is_none_or(|(x, y)| !x.compare(y).is_gt())
        }))
}

/// Divide by one minus the requested margin at the money working scale.
pub fn minimum_price_for_margin(cost: &str, margin: &str, currency: &str) -> Result<Money> {
    let divisor = Money::new("1", currency)?.subtract(&money(margin, currency)?)?;
    if !divisor.amount().compare(&decimal("0")?).is_gt() {
        return Err(PriceError("PRICE_BELOW_MIN_MARGIN"));
    }
    Ok(money(cost, currency)?.divide(divisor.amount(), WORKING_SCALE, RoundingMode::HalfUp)?)
}
