// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::{
    Val,
    number::{as_integer, integer},
};
use time::{Date, Month};

const EPOCH: i32 = 2_440_588;
const DAY: i64 = 86_400_000;
pub(crate) const FIRST: i64 = -62_135_596_800_000;
pub(crate) const LAST: i64 = 253_402_300_799_999;

fn from_parts(y: i64, m: i64, d: i64) -> Option<i32> {
    if !(1..=9999).contains(&y) {
        return None;
    }
    let month = Month::try_from(u8::try_from(m).ok()?).ok()?;
    let date = Date::from_calendar_date(y as i32, month, u8::try_from(d).ok()?).ok()?;
    Some(date.to_julian_day() - EPOCH)
}
fn date(day: i32) -> Option<Date> {
    let d = Date::from_julian_day(EPOCH.checked_add(day)?).ok()?;
    (1..=9999).contains(&d.year()).then_some(d)
}
fn digits(s: &str) -> Option<i64> {
    if !s.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}
pub(crate) fn parse_date(text: &str) -> Option<i32> {
    if text.len() != 10 || !text.is_ascii() || &text[4..5] != "-" || &text[7..8] != "-" {
        return None;
    }
    from_parts(
        digits(&text[..4])?,
        digits(&text[5..7])?,
        digits(&text[8..])?,
    )
}
fn clock(s: &str) -> Option<(i64, i64)> {
    if s.len() != 5 || s.as_bytes()[2] != b':' {
        return None;
    }
    let h = digits(&s[..2])?;
    let m = digits(&s[3..])?;
    (m < 60).then_some((h, m))
}

/// Only ISO dates with an explicit zone are valid stored instants.
pub(crate) fn parse_datetime(text: &str) -> Option<i64> {
    if !text.is_ascii() {
        return None;
    }
    let (day, rest) = text.split_once('T')?;
    let date = i64::from(parse_date(day)?);
    let (local, offset) = if let Some(local) = rest.strip_suffix('Z') {
        (local, 0)
    } else {
        let (local, zone) = rest.split_at_checked(rest.len().checked_sub(6)?)?;
        let sign = match zone.as_bytes()[0] {
            b'+' => 1,
            b'-' => -1,
            _ => return None,
        };
        let (h, m) = clock(&zone[1..])?;
        if h >= 24 {
            return None;
        }
        (local, sign * (h * 60 + m))
    };
    let (h, m) = clock(local.get(..5)?)?;
    let (s, ms) = if local.len() == 5 {
        (0, 0)
    } else {
        let seconds = local[5..].strip_prefix(':')?;
        let (s, ms) = if let Some((s, f)) = seconds.split_once('.') {
            if !(1..=3).contains(&f.len()) {
                return None;
            }
            (s, digits(f)? * 10i64.pow(3 - f.len() as u32))
        } else {
            (seconds, 0)
        };
        if s.len() != 2 {
            return None;
        }
        (digits(s)?, ms)
    };
    if s >= 60 || h > 24 || (h == 24 && m + s + ms != 0) {
        return None;
    }
    let instant = date * DAY + (h * 60 + m - offset) * 60_000 + s * 1000 + ms;
    (FIRST..=LAST).contains(&instant).then_some(instant)
}

pub(crate) fn date_text(n: i32) -> Result<String, &'static str> {
    let d = date(n).ok_or("INVALID_DATE")?;
    Ok(format!(
        "{:04}-{:02}-{:02}",
        d.year(),
        u8::from(d.month()),
        d.day()
    ))
}
pub(crate) fn instant_text(n: i64) -> Result<String, &'static str> {
    if !(FIRST..=LAST).contains(&n) {
        return Err("INVALID_DATE");
    }
    let day = date_text(n.div_euclid(DAY) as i32)?;
    let t = n.rem_euclid(DAY);
    Ok(format!(
        "{day}T{:02}:{:02}:{:02}.{:03}Z",
        t / 3_600_000,
        t / 60_000 % 60,
        t / 1000 % 60,
        t % 1000
    ))
}
fn add_months(day: i32, months: i64) -> Option<i32> {
    let d = date(day)?;
    let index = i64::from(d.year()) * 12 + i64::from(u8::from(d.month())) - 1 + months;
    let y = index.div_euclid(12);
    let m = index.rem_euclid(12) + 1;
    (1..=d.day())
        .rev()
        .find_map(|day| from_parts(y, m, i64::from(day)))
}

fn whole_months(a: Date, b: Date) -> i32 {
    if b < a {
        return -whole_months(b, a);
    }
    (b.year() - a.year()) * 12 + i32::from(u8::from(b.month()))
        - i32::from(u8::from(a.month()))
        - i32::from(b.day() < a.day())
}

pub(crate) fn call(name: &str, args: &[Val], today: Option<i32>) -> Result<Val, &'static str> {
    const INVALID: &str = "INVALID_DATE";
    let count = |v: &Val| match v {
        Val::Number(n) => as_integer(n),
        _ => Err("INVALID_ARGUMENT"),
    };
    let read = |v: &Val| match v {
        Val::Date(day) => date(*day).ok_or(INVALID),
        Val::Datetime(ms) => date(ms.div_euclid(DAY) as i32).ok_or(INVALID),
        _ => Err(INVALID),
    };
    match (name, args) {
        ("today", []) => Ok(Val::Date(today.ok_or("INVALID_ARGUMENT")?)),
        ("date", [y, m, d]) => {
            let part = |v| count(v).map_err(|_| INVALID);
            Ok(Val::Date(
                from_parts(part(y)?, part(m)?, part(d)?).ok_or(INVALID)?,
            ))
        }
        ("year" | "month" | "day", [v]) => {
            let d = read(v)?;
            let n = match name {
                "year" => i64::from(d.year()),
                "month" => i64::from(u8::from(d.month())),
                _ => i64::from(d.day()),
            };
            Ok(Val::Number(integer(n)?))
        }
        ("add_days" | "add_months", [Val::Date(d), amount]) => {
            let n = count(amount)?;
            let day = if name == "add_months" {
                add_months(*d, n)
            } else {
                i32::try_from(i64::from(*d) + n)
                    .ok()
                    .filter(|x| date(*x).is_some())
            };
            Ok(Val::Date(day.ok_or(INVALID)?))
        }
        ("days_between" | "months_between" | "years_between", [a, b]) => {
            let (a, b) = (read(a)?, read(b)?);
            let n = match name {
                "days_between" => b.to_julian_day() - a.to_julian_day(),
                "months_between" => whole_months(a, b),
                _ => whole_months(a, b) / 12,
            };
            Ok(Val::Number(integer(i64::from(n))?))
        }
        _ => Err("UNKNOWN_FUNCTION"),
    }
}
