// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const DAY: u64 = 86_400_000;
/// Days of a year before each month.
const BEFORE: [u64; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];

fn number(digits: &str) -> Option<u64> {
    let is_number = digits.bytes().all(|byte| byte.is_ascii_digit());
    is_number.then(|| digits.parse().ok()).flatten()
}

/// Three numbers with this many digits.
fn three(text: &str, between: char, digits: [usize; 3]) -> Option<[u64; 3]> {
    let mut parts = text.split(between);
    let mut found = [0; 3];
    for (found, digits) in found.iter_mut().zip(digits) {
        *found = number(parts.next().filter(|part| part.len() == digits)?)?;
    }
    parts.next().is_none().then_some(found)
}

/// Days from the first one of the year 1 to the last one of this year.
const fn days_until_end(year: u64) -> u64 {
    year * 365 + year / 4 - year / 100 + year / 400
}

/// Milliseconds since 1970 of a time such as `2026-12-01T12:00:00Z`, if there is such a time.
pub fn time_of(text: &str) -> Option<u64> {
    let text = text.strip_suffix('Z')?;
    let (text, part) = match text.split_once('.') {
        Some((text, part)) => (text, number(part).filter(|_| part.len() == 3)?),
        None => (text, 0),
    };
    let (date, clock) = text.split_once('T')?;
    let [year, month, day] = three(date, '-', [4, 2, 2])?;
    let [hour, minute, second] = three(clock, ':', [2, 2, 2])?;
    let is_leap = days_until_end(year) - days_until_end(year.checked_sub(1)?) == 366;
    let length = match month {
        2 => 28 + u64::from(is_leap),
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    if year < 1970 || !(1..=length).contains(&day) || hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    let before = BEFORE.get(usize::try_from(month).ok()?.checked_sub(1)?)?;
    let days = days_until_end(year - 1) - days_until_end(1969) + before + day - 1;
    let days = days + u64::from(is_leap && month > 2);
    Some(days * DAY + ((hour * 60 + minute) * 60 + second) * 1000 + part)
}

/// The number before this unit, which is taken off. Without the unit it is 0.
fn take(rest: &mut &str, unit: char) -> Option<u64> {
    let Some((digits, after)) = rest.split_once(unit) else {
        return Some(0);
    };
    *rest = after;
    number(digits).filter(|_| (1..=5).contains(&digits.len()))
}

/// Milliseconds of a duration such as `PT24H` or `P30D`.
pub fn span_of(text: &str) -> Option<u64> {
    let text = text.strip_prefix('P').filter(|text| !text.is_empty())?;
    let (mut days, mut clock) = match text.split_once('T') {
        Some((_, "")) => return None,
        Some(parts) => parts,
        None => (text, ""),
    };
    let seconds = take(&mut days, 'D')? * 86_400
        + take(&mut clock, 'H')? * 3600
        + take(&mut clock, 'M')? * 60
        + take(&mut clock, 'S')?;
    (days.is_empty() && clock.is_empty()).then_some(seconds * 1000)
}
