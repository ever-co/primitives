// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::{ScheduleError, ScheduleError::InvalidCron, Timestamp};
use jiff::{
    civil::{Date, DateTime},
    tz::TimeZone,
};
use std::collections::BTreeSet;

const MONTHS: &[&str] = &[
    "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
];
const DAYS: &[&str] = &["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"];

type Field = BTreeSet<i8>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cron {
    minute: Field,
    hour: Field,
    day_of_month: Field,
    month: Field,
    day_of_week: Field,
    either_day: bool,
}

fn number(text: &str) -> Result<u64, ScheduleError> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(InvalidCron);
    }
    text.parse().map_err(|_| InvalidCron)
}

fn field(text: &str, min: i8, max: i8, aliases: &[&str]) -> Result<Field, ScheduleError> {
    let parse = |s: &str| -> Result<i8, ScheduleError> {
        if let Some(i) = aliases.iter().position(|name| s.eq_ignore_ascii_case(name)) {
            return Ok(min + i as i8);
        }
        let n = i8::try_from(number(s)?).map_err(|_| InvalidCron)?;
        (min..=max).contains(&n).then_some(n).ok_or(InvalidCron)
    };
    let mut values = Field::new();
    for token in text.split(',').filter(|s| !s.is_empty()) {
        let (range, step) = match token.split_once('/') {
            Some((range, raw)) => (range, number(raw)?),
            None => (token, 1),
        };
        if !(1..=9_007_199_254_740_991).contains(&step) {
            return Err(InvalidCron);
        }
        let (first, last) = if range == "*" {
            (min, max)
        } else if let Some((a, b)) = range.split_once('-') {
            (parse(a)?, parse(b)?)
        } else {
            let start = parse(range)?;
            (start, if token.contains('/') { max } else { start })
        };
        if last < first {
            return Err(InvalidCron);
        }
        // A step wider than the field selects just its first value, even on 32-bit hosts.
        values.extend((first..=last).step_by(step.min(60) as usize));
    }
    if values.is_empty() {
        return Err(InvalidCron);
    }
    Ok(values)
}

impl std::str::FromStr for Cron {
    type Err = ScheduleError;
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.encode_utf16().count() > 4096 {
            return Err(InvalidCron);
        }
        let mut parts = text
            .split(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}')
            .filter(|s| !s.is_empty());
        let minute = parts.next().ok_or(InvalidCron)?;
        let hour = parts.next().ok_or(InvalidCron)?;
        let dom = parts.next().ok_or(InvalidCron)?;
        let month = parts.next().ok_or(InvalidCron)?;
        let dow = parts.next().ok_or(InvalidCron)?;
        if parts.next().is_some() {
            return Err(InvalidCron);
        }
        let mut day_of_week = field(dow, 0, 7, DAYS)?;
        if day_of_week.remove(&7) {
            day_of_week.insert(0);
        }
        Ok(Self {
            minute: field(minute, 0, 59, &[])?,
            hour: field(hour, 0, 23, &[])?,
            day_of_month: field(dom, 1, 31, &[])?,
            month: field(month, 1, 12, MONTHS)?,
            day_of_week,
            either_day: dom != "*" && dow != "*",
        })
    }
}

impl Cron {
    fn matches_day(&self, date: Date) -> bool {
        if !self.month.contains(&date.month()) {
            return false;
        }
        let dom = self.day_of_month.contains(&date.day());
        let dow = self
            .day_of_week
            .contains(&date.weekday().to_sunday_zero_offset());
        if self.either_day {
            dom || dow
        } else {
            dom && dow
        }
    }

    /// Check a UTC minute, ignoring seconds and subseconds.
    #[must_use]
    pub fn matches(&self, instant: Timestamp) -> bool {
        let civil = TimeZone::UTC.to_datetime(instant);
        self.minute.contains(&civil.minute())
            && self.hour.contains(&civil.hour())
            && self.matches_day(civil.date())
    }

    /// Search the 44,640 whole minutes immediately after the supplied UTC instant.
    #[must_use]
    pub fn next_after(&self, instant: Timestamp) -> Option<Timestamp> {
        TimeZone::UTC
            .to_timestamp(self.next_wall(TimeZone::UTC.to_datetime(instant))?)
            .ok()
    }

    pub(crate) fn next_wall(&self, from: DateTime) -> Option<DateTime> {
        let mut day = from.date();
        for index in 0..=31 {
            if self.matches_day(day) {
                for &hour in &self.hour {
                    for &minute in &self.minute {
                        let time = (hour, minute);
                        let start = (from.hour(), from.minute());
                        if index == 0 && time <= start {
                            continue;
                        }
                        if index == 31 && time > start {
                            return None;
                        }
                        return Some(day.at(hour, minute, 0, 0));
                    }
                }
            }
            day = day.tomorrow().ok()?;
        }
        None
    }
}
