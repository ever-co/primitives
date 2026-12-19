// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use std::collections::BTreeSet;

const MONTHS: [&str; 12] = [
    "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
];
const WEEKDAYS: [&str; 7] = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];
const LONGEST_MONTHS: [usize; 12] = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Schedule {
    Invalid,
    /// It runs more than once in an hour.
    Frequent,
    Hourly,
}

/// The blanks that may stand around a field of a schedule and around a reference.
pub(crate) fn is_blank(letter: char) -> bool {
    letter.is_whitespace() && letter != '\u{85}' || letter == '\u{feff}'
}

/// A number of any length. One that is too long is larger than every limit.
fn digits(text: &str) -> Option<usize> {
    let correct = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    correct.then(|| text.parse().unwrap_or(usize::MAX))
}

/// The values that one field of a schedule names, such as `1,5-9/2`. `None` when it is no field.
fn values_of(field: &str, least: usize, most: usize, names: &[&str]) -> Option<BTreeSet<usize>> {
    let number_of = |text: &str| {
        let named = names
            .iter()
            .position(|name| name.eq_ignore_ascii_case(text));
        named.map(|at| least + at).or_else(|| digits(text))
    };
    let mut values = BTreeSet::new();
    for part in field.split(',').filter(|part| !part.is_empty()) {
        let (range, width) = match part.split_once('/') {
            Some((range, width)) => (range, Some(digits(width)?)),
            None => (part, None),
        };
        let (start, end) = match range.split_once('-') {
            Some((first, last)) => (number_of(first)?, number_of(last)?),
            None if range == "*" => (least, most),
            None => {
                let start = number_of(range)?;
                (start, if width.is_some() { most } else { start })
            }
        };
        let every = width.unwrap_or(1);
        if every < 1 || start < least || start > end || end > most {
            return None;
        }
        values.extend((start..=end).step_by(every));
    }
    (!values.is_empty()).then_some(values)
}

/// Read a schedule of five fields. `None` when it is none.
fn read(text: &str) -> Option<Schedule> {
    let fields: Vec<&str> = text
        .split(is_blank)
        .filter(|field| !field.is_empty())
        .collect();
    let [minute, hour, day, month, weekday] = fields[..] else {
        return None;
    };
    let minutes = values_of(minute, 0, 59, &[])?;
    values_of(hour, 0, 23, &[])?;
    let days = values_of(day, 1, 31, &[])?;
    let months = values_of(month, 1, 12, &MONTHS)?;
    values_of(weekday, 0, 7, &WEEKDAYS)?;
    // A day such as 31 February never comes. If a weekday is named too, the schedule also runs on that
    // one.
    let first = days.first().copied().unwrap_or_default();
    let comes = weekday != "*" || months.iter().any(|at| first <= LONGEST_MONTHS[at - 1]);
    // With two minutes in an hour the runs lie closer together than an hour, with one they never do.
    Some(if minutes.len() > 1 && comes {
        Schedule::Frequent
    } else {
        Schedule::Hourly
    })
}

pub(crate) fn judge_schedule(text: &str) -> Schedule {
    read(text).unwrap_or(Schedule::Invalid)
}
