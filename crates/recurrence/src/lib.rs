// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use serde::{Deserialize, Serialize};
use time::{Date, Month};

pub const LAST_DAY_OF_MONTH: i8 = -1;
pub const MAX_PREVIEW: usize = 10_000;
const MAX_INPUT: i64 = 9_007_199_254_740_991;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecurrenceError {
    InvalidRule,
    InvalidDay,
    InvalidCount,
    OutOfRange,
    PreviewLimit,
}
impl RecurrenceError {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidRule => "RECURRENCE_INVALID_RULE",
            Self::InvalidDay => "RECURRENCE_INVALID_DAY",
            Self::InvalidCount => "RECURRENCE_INVALID_COUNT",
            Self::OutOfRange => "RECURRENCE_OUT_OF_RANGE",
            Self::PreviewLimit => "RECURRENCE_PREVIEW_LIMIT",
        }
    }
}
impl std::fmt::Display for RecurrenceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}
impl std::error::Error for RecurrenceError {}
use RecurrenceError::{InvalidCount, InvalidDay, InvalidRule, OutOfRange, PreviewLimit};
type Result<T> = std::result::Result<T, RecurrenceError>;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Frequency {
    Daily,
    Weekly,
    Monthly,
    Quarterly,
    HalfYearly,
    Yearly,
}

pub const LAST_WEEKDAY_OF_MONTH: i8 = -1;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
pub struct MonthlyWeekday {
    pub weekday: Weekday,
    pub position: i8,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Rule {
    pub frequency: Frequency,
    pub start_on: String,
    pub interval: Option<i64>,
    pub day_of_month: Option<i8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weekdays: Option<Vec<Weekday>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_week_on: Option<Weekday>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weekday_of_month: Option<MonthlyWeekday>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip_missing_day: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip_dates: Option<Vec<String>>,
    pub end_on: Option<String>,
    pub max_occurrences: Option<i64>,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Period {
    pub index: i64,
    pub start_day: String,
    pub end_day: String,
    pub run_day: String,
}

fn day(text: &str) -> Result<Date> {
    if text.len() != 10
        || !text.is_ascii()
        || text.as_bytes()[4] != b'-'
        || text.as_bytes()[7] != b'-'
        || !text
            .bytes()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
    {
        return Err(InvalidDay);
    }
    let year = text[..4].parse::<i32>().map_err(|_| InvalidDay)?;
    if year < 1 {
        return Err(InvalidDay);
    }
    let month = Month::try_from(text[5..7].parse::<u8>().map_err(|_| InvalidDay)?)
        .map_err(|_| InvalidDay)?;
    Date::from_calendar_date(year, month, text[8..].parse().map_err(|_| InvalidDay)?)
        .map_err(|_| InvalidDay)
}

fn format_day(date: Date) -> String {
    format!(
        "{:04}-{:02}-{:02}",
        date.year(),
        date.month() as u8,
        date.day()
    )
}

fn shift_days(start: Date, days: i64) -> Option<Date> {
    let n = i64::from(start.to_julian_day()).checked_add(days)?;
    let result = Date::from_julian_day(n.try_into().ok()?).ok()?;
    (1..=9999).contains(&result.year()).then_some(result)
}
fn month_index(day: Date) -> i64 {
    i64::from(day.year() - 1) * 12 + i64::from(day.month() as u8) - 1
}
fn shift_months(start: Date, months: i64, anchor: Option<i8>) -> Option<Date> {
    let index = month_index(start).checked_add(months)?;
    if !(0..9999 * 12).contains(&index) {
        return None;
    }
    let year = (index / 12 + 1) as i32;
    let month = Month::try_from((index % 12 + 1) as u8).ok()?;
    let last = month.length(year);
    let date = match anchor {
        Some(LAST_DAY_OF_MONTH) => last,
        Some(d) => u8::try_from(d).ok()?.min(last),
        None => start.day().min(last),
    };
    Date::from_calendar_date(year, month, date).ok()
}

fn integer(n: i64) -> Result<()> {
    if !(-MAX_INPUT..=MAX_INPUT).contains(&n) {
        return Err(InvalidCount);
    }
    Ok(())
}

#[must_use]
pub fn is_real_day(text: &str) -> bool {
    day(text).is_ok()
}
pub fn add_days_to_day(text: &str, days: i64) -> Result<String> {
    integer(days)?;
    shift_days(day(text)?, days)
        .map(format_day)
        .ok_or(OutOfRange)
}
pub fn days_between(from: &str, to: &str) -> Result<i64> {
    Ok(i64::from(
        day(to)?.to_julian_day() - day(from)?.to_julian_day(),
    ))
}
pub fn add_months_to_day(text: &str, months: i64) -> Result<String> {
    integer(months)?;
    shift_months(day(text)?, months, None)
        .map(format_day)
        .ok_or(OutOfRange)
}

fn weekday(date: Date) -> i64 {
    i64::from(date.weekday().number_days_from_monday())
}

fn selected_month(
    start: Date,
    offset: i64,
    anchor: Option<i8>,
    choice: Option<MonthlyWeekday>,
) -> Option<Date> {
    let Some(choice) = choice else {
        let date = shift_months(start, offset, anchor)?;
        let wanted = anchor.unwrap_or(start.day() as i8);
        return (date.day() as i8 >= wanted).then_some(date);
    };
    let last = choice.position == LAST_WEEKDAY_OF_MONTH;
    let edge = shift_months(
        start,
        offset,
        Some(if last { LAST_DAY_OF_MONTH } else { 1 }),
    )?;
    let distance = choice.weekday as i64 - weekday(edge);
    let delta = if last {
        -(-distance).rem_euclid(7)
    } else {
        distance.rem_euclid(7) + 7 * (i64::from(choice.position) - 1)
    };
    let date = shift_days(edge, delta)?;
    (date.month() == edge.month()).then_some(date)
}

#[derive(Clone, Debug)]
enum Selection {
    Regular,
    Weekly(Vec<i64>),
    Monthly {
        choice: Option<MonthlyWeekday>,
        cycle: i64,
        steps: Vec<i64>,
    },
}

impl Selection {
    fn new(rule: &Rule, start: Date, months: bool, stride: i64) -> Result<Self> {
        let choice = rule.weekday_of_month;
        if let Some(target) = choice
            && (!months || rule.day_of_month.is_some() || !matches!(target.position, -1 | 1..=5))
        {
            return Err(InvalidRule);
        }
        if let Some(days) = &rule.weekdays {
            if days.is_empty() || rule.frequency != Frequency::Weekly {
                return Err(InvalidRule);
            }
            let first = rule.start_week_on.unwrap_or(Weekday::Monday) as i64;
            let position = (weekday(start) - first).rem_euclid(7);
            let mut offsets: Vec<_> = days
                .iter()
                .map(|d| {
                    let delta = (*d as i64 - first).rem_euclid(7) - position;
                    delta.rem_euclid(stride)
                })
                .collect();
            offsets.sort_unstable();
            offsets.dedup();
            return Ok(Self::Weekly(offsets));
        }
        if !months || (choice.is_none() && !rule.skip_missing_day.unwrap_or(false)) {
            return Ok(Self::Regular);
        }
        // Only one Gregorian cycle is needed, even for an impossible date.
        let (mut a, mut b) = (4800, stride % 4800);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        let cycle = 4800 / a;
        let horizon = 1 + (9999 * 12 - 1 - month_index(start)) / stride;
        let steps = (0..cycle.min(horizon))
            .filter(|i| selected_month(start, i * stride, rule.day_of_month, choice).is_some())
            .collect();
        Ok(Self::Monthly {
            choice,
            cycle,
            steps,
        })
    }
}

/// An immutable, checked rule. Every lookup is anchored to the original start.
#[derive(Clone, Debug)]
pub struct Calendar {
    start: Date,
    end: Option<Date>,
    count: Option<i64>,
    months: bool,
    stride: i64,
    anchor: Option<i8>,
    lead: i64,
    selection: Selection,
    excluded: std::collections::BTreeSet<Date>,
}

impl Calendar {
    pub fn new(rule: &Rule) -> Result<Self> {
        let start = day(&rule.start_on).map_err(|_| InvalidRule)?;
        let end = rule
            .end_on
            .as_deref()
            .map(day)
            .transpose()
            .map_err(|_| InvalidRule)?;
        let interval = rule.interval.unwrap_or(1);
        let anchor = rule.day_of_month;
        if !(1..=MAX_INPUT).contains(&interval)
            || rule
                .max_occurrences
                .is_some_and(|n| !(0..=MAX_INPUT).contains(&n))
            || !matches!(anchor, None | Some(-1 | 1..=31))
        {
            return Err(InvalidRule);
        }
        let (months, unit) = match rule.frequency {
            Frequency::Daily => (false, 1),
            Frequency::Weekly => (false, 7),
            Frequency::Monthly => (true, 1),
            Frequency::Quarterly => (true, 3),
            Frequency::HalfYearly => (true, 6),
            Frequency::Yearly => (true, 12),
        };
        let stride = interval * unit;
        let selection = Selection::new(rule, start, months, stride)?;
        let first = match &selection {
            Selection::Monthly { choice, .. } => selected_month(start, 0, anchor, *choice),
            _ => shift_months(start, 0, anchor),
        };
        let lead = i64::from(months && first.is_some_and(|d| d < start));
        let excluded = rule
            .skip_dates
            .iter()
            .flatten()
            .map(|s| day(s).map_err(|_| InvalidRule))
            .collect::<Result<_>>()?;
        Ok(Self {
            start,
            end,
            count: rule.max_occurrences,
            months,
            stride,
            selection,
            excluded,
            anchor,
            lead,
        })
    }

    fn raw(&self, index: i64) -> Option<Date> {
        if index < 0 {
            return None;
        }
        let slot = index.checked_add(self.lead)?;
        match &self.selection {
            Selection::Weekly(offsets) => {
                let width = offsets.len() as i64;
                let days = (slot / width)
                    .checked_mul(self.stride)?
                    .checked_add(offsets[(slot % width) as usize])?;
                return shift_days(self.start, days);
            }
            Selection::Monthly {
                choice,
                cycle,
                steps,
            } => {
                let width = steps.len() as i64;
                if width == 0 {
                    return None;
                }
                let step = (slot / width)
                    .checked_mul(*cycle)?
                    .checked_add(steps[(slot % width) as usize])?;
                return selected_month(
                    self.start,
                    step.checked_mul(self.stride)?,
                    self.anchor,
                    *choice,
                );
            }
            Selection::Regular => {}
        }
        let offset = slot.checked_mul(self.stride)?;
        if self.months {
            shift_months(self.start, offset, self.anchor)
        } else {
            shift_days(self.start, offset)
        }
    }

    fn limited(&self, index: i64) -> Option<Date> {
        if self.count.is_some_and(|n| index >= n) {
            return None;
        }
        self.raw(index)
            .filter(|d| self.end.is_none_or(|end| *d <= end))
    }

    pub fn occurrence_at(&self, index: i64) -> Result<Option<String>> {
        integer(index)?;
        Ok(self.limited(index).map(format_day))
    }

    fn rank(&self, to: Date) -> i64 {
        if to < self.start {
            return -1;
        }
        let elapsed = if self.months {
            month_index(to) - month_index(self.start)
        } else {
            i64::from(to.to_julian_day() - self.start.to_julian_day())
        };
        if !matches!(self.selection, Selection::Regular) {
            let mut lo = -1;
            let mut hi = 1 + if self.months {
                elapsed / self.stride
            } else {
                elapsed
            };
            while hi - lo > 1 {
                let mid = (lo + hi) / 2;
                if self.raw(mid).is_some_and(|d| d <= to) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            return lo;
        }
        let index = elapsed / self.stride - self.lead;
        if index < 0 {
            return -1;
        }
        if self.raw(index).is_none_or(|candidate| candidate > to) {
            index - 1
        } else {
            index
        }
    }

    /// Ignore count and end day, matching the unbounded sequence used for periods.
    pub fn last_occurrence_index_on_or_before(&self, text: &str) -> Result<i64> {
        Ok(self.rank(day(text)?))
    }

    pub fn period_at(&self, index: i64) -> Result<Period> {
        integer(index)?;
        if index < 0 {
            return Err(InvalidCount);
        }
        let start = self.raw(index).ok_or(OutOfRange)?;
        let run = self.raw(index + 1).ok_or(OutOfRange)?;
        let end = shift_days(run, -1).ok_or(OutOfRange)?;
        Ok(Period {
            index,
            start_day: format_day(start),
            end_day: format_day(end),
            run_day: format_day(run),
        })
    }

    pub fn iterate(&self, from: &str, to: &str) -> Result<impl Iterator<Item = String> + '_> {
        let from = day(from)?;
        let to = day(to)?;
        let mut index = self.rank(from);
        if index < 0 || self.raw(index) != Some(from) {
            index += 1;
        }
        Ok((index..)
            .map_while(move |i| self.limited(i).filter(|d| *d <= to))
            .filter(|d| !self.excluded.contains(d))
            .map(format_day)
            .fuse())
    }

    pub fn occurrences_between(&self, from: &str, to: &str) -> Result<Vec<String>> {
        let values: Vec<_> = self.iterate(from, to)?.take(MAX_PREVIEW + 1).collect();
        if values.len() > MAX_PREVIEW {
            return Err(PreviewLimit);
        }
        Ok(values)
    }

    pub fn next_occurrences(&self, after: &str, count: i64) -> Result<Vec<String>> {
        integer(count)?;
        if count < 0 {
            return Err(InvalidCount);
        }
        if count > MAX_PREVIEW as i64 {
            return Err(PreviewLimit);
        }
        let first = self.rank(day(after)?) + 1;
        Ok((first..)
            .map_while(|i| self.limited(i))
            .filter(|d| !self.excluded.contains(d))
            .take(count as usize)
            .map(format_day)
            .collect())
    }
}
