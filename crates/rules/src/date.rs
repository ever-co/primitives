// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use super::*;
use time::{Date, Month};

pub(super) fn date_instant(value: &Value) -> Option<f64> {
    if let Some(ms) = value.as_f64() {
        return ms.is_finite().then_some(ms);
    }
    let text = value.as_str()?;
    if !text.is_ascii() {
        return None;
    }
    let date = text.get(..10)?;
    let bytes = date.as_bytes();
    if bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let year = i32::from(two_digits(&bytes[0..2])?) * 100 + i32::from(two_digits(&bytes[2..4])?);
    let month = Month::try_from(two_digits(&bytes[5..7])?).ok()?;
    let day = two_digits(&bytes[8..10])?;
    let midnight = Date::from_calendar_date(year, month, day)
        .ok()?
        .midnight()
        .assume_utc()
        .unix_timestamp()
        * 1000;
    if text.len() == 10 {
        return Some(midnight as f64);
    }
    let clock = text.get(10..)?.strip_prefix('T')?;
    let (clock, offset) = if let Some(part) = clock.strip_suffix('Z') {
        (part, 0)
    } else {
        let (part, zone) = clock.split_at_checked(clock.len().checked_sub(6)?)?;
        let bytes = zone.as_bytes();
        let sign = match bytes[0] {
            b'+' => 1,
            b'-' => -1,
            _ => return None,
        };
        let hours = two_digits(&bytes[1..3])?;
        let minutes = two_digits(&bytes[4..])?;
        if bytes[3] != b':' || hours >= 24 || minutes >= 60 {
            return None;
        }
        (part, sign * (i64::from(hours) * 60 + i64::from(minutes)))
    };
    let (clock, ms) = if let Some((part, frac)) = clock.split_once('.') {
        if part.len() != 8
            || !(1..=3).contains(&frac.len())
            || !frac.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        let scale = match frac.len() {
            1 => 100,
            2 => 10,
            _ => 1,
        };
        (part, frac.parse::<i64>().ok()? * scale)
    } else {
        (clock, 0)
    };
    let bytes = clock.as_bytes();
    if !matches!(bytes.len(), 5 | 8) || bytes[2] != b':' {
        return None;
    }
    let hour = two_digits(&bytes[..2])?;
    let minute = two_digits(&bytes[3..5])?;
    let second = if bytes.len() == 8 {
        if bytes[5] != b':' {
            return None;
        }
        two_digits(&bytes[6..8])?
    } else {
        0
    };
    if minute >= 60
        || second >= 60
        || hour > 24
        || (hour == 24 && (minute != 0 || second != 0 || ms != 0))
    {
        return None;
    }
    // Work in integer milliseconds until the final conversion, including dates before the epoch.
    let minutes = i64::from(hour) * 60 + i64::from(minute) - offset;
    Some((midnight + minutes * 60_000 + i64::from(second) * 1000 + ms) as f64)
}

fn two_digits(bytes: &[u8]) -> Option<u8> {
    match bytes {
        [a @ b'0'..=b'9', b @ b'0'..=b'9'] => Some((a - b'0') * 10 + (b - b'0')),
        _ => None,
    }
}
