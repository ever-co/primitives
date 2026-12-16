// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

mod cron;
pub use cron::Cron;
use jiff::{SignedDuration, tz::TimeZone};
pub use jiff::{Timestamp, civil::DateTime};
use std::fmt;

pub const DATABASE_VERSION: &str = jiff_tzdb::VERSION;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScheduleError {
    InvalidCron,
    InvalidZone,
}
impl ScheduleError {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidCron => "SCHEDULE_CRON_INVALID",
            Self::InvalidZone => "SCHEDULE_ZONE_INVALID",
        }
    }
}
impl fmt::Display for ScheduleError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}
impl std::error::Error for ScheduleError {}

/// A named zone from the bundled database. No operating system configuration is read.
#[derive(Clone, Debug)]
pub struct Zone(TimeZone);

impl std::str::FromStr for Zone {
    type Err = ScheduleError;
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        if matches!(name, "GMT" | "UTC") {
            return Ok(Self(TimeZone::UTC));
        }
        let Some((area, location)) = name.split_once('/') else {
            return Err(ScheduleError::InvalidZone);
        };
        if !area.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
            || area.len() < 2
            || !area.as_bytes()[1..].iter().all(u8::is_ascii_lowercase)
            || (area != "Etc"
                && location.split('/').any(|part| {
                    let bytes = part.as_bytes();
                    !bytes.first().is_some_and(u8::is_ascii_uppercase)
                        || !bytes.get(1).is_some_and(u8::is_ascii_lowercase)
                }))
        {
            return Err(ScheduleError::InvalidZone);
        }
        let (canonical, bytes) = jiff_tzdb::get(name).ok_or(ScheduleError::InvalidZone)?;
        if area == "Etc" && canonical != name {
            return Err(ScheduleError::InvalidZone);
        }
        TimeZone::tzif(canonical, bytes)
            .map(Self)
            .map_err(|_| ScheduleError::InvalidZone)
    }
}
impl Default for Zone {
    fn default() -> Self {
        Self(TimeZone::UTC)
    }
}
impl Zone {
    #[must_use]
    pub fn to_wall(&self, at: Timestamp) -> DateTime {
        self.0.to_datetime(at)
    }

    /// Resolve a fold to its earlier instant. Shift a missing wall time forward by the gap.
    #[must_use]
    pub fn from_wall(&self, at: DateTime) -> Option<Timestamp> {
        self.0.to_timestamp(at).ok()
    }

    #[must_use]
    pub fn offset_millis(&self, at: Timestamp) -> i64 {
        i64::from(self.0.to_offset(at).seconds()) * 1000
    }

    fn search_start(&self, at: Timestamp) -> Option<DateTime> {
        let day = SignedDuration::from_secs(86_400);
        let earlier = self.offset_millis(at.checked_sub(day).ok()?);
        let later = self.offset_millis(at.checked_add(day).ok()?);
        let slack = SignedDuration::from_millis((later - earlier).max(0));
        self.to_wall(at).checked_sub(slack).ok()
    }
}

/// The host owns the rule dialect and must bound the cost of each evaluation.
/// Both arguments are wall times in the same zone. The anchor stays fixed across missed runs.
pub trait RuleHost {
    fn next_slot(&mut self, rule: &str, anchor: DateTime, after: DateTime) -> Option<DateTime>;
}

#[derive(Clone, Debug)]
pub struct Schedule {
    pub from: Timestamp,
    pub now: Option<Timestamp>,
    pub zone: Zone,
    pub ends_at: Option<Timestamp>,
    pub max_occurrences: Option<u64>,
    pub occurred: u64,
}

impl Schedule {
    #[must_use]
    pub fn new(from: Timestamp) -> Self {
        Self {
            from,
            now: None,
            zone: Zone::default(),
            ends_at: None,
            max_occurrences: None,
            occurred: 0,
        }
    }

    /// Compatibility for previously stored zone names. Validate new writes with `Zone::from_str`.
    #[must_use]
    pub fn with_stored_zone(mut self, name: &str) -> Self {
        self.zone = name.parse().unwrap_or_default();
        self
    }

    #[must_use]
    pub fn next_cron(&self, cron: &Cron) -> Option<Timestamp> {
        self.search(|cursor| cron.next_wall(cursor))
    }

    /// A nonempty rule takes precedence, even when exhausted or invalid.
    pub fn next_template(
        &self,
        rule: Option<&str>,
        cron: Option<&Cron>,
        host: &mut dyn RuleHost,
    ) -> Option<Timestamp> {
        let Some(rule) = rule.filter(|s| !s.is_empty()) else {
            return self.next_cron(cron?);
        };
        if rule.trim().is_empty() || rule.encode_utf16().count() > 200 {
            return None;
        }
        let local = self.zone.to_wall(self.from);
        let anchor = local.date().at(local.hour(), local.minute(), 0, 0);
        self.search(|cursor| host.next_slot(rule, anchor, cursor))
    }

    fn search(&self, mut next: impl FnMut(DateTime) -> Option<DateTime>) -> Option<Timestamp> {
        let start = self.now.unwrap_or(self.from).max(self.from);
        if self.max_occurrences.is_some_and(|max| self.occurred >= max)
            || self.ends_at.is_some_and(|end| end <= start)
        {
            return None;
        }
        let mut cursor = self.zone.search_start(start)?;
        for _ in 0..100_000 {
            let slot = next(cursor)?;
            if slot <= cursor {
                return None;
            }
            let at = self.zone.from_wall(slot)?;
            if at > start {
                return self.ends_at.is_none_or(|end| at <= end).then_some(at);
            }
            cursor = slot;
        }
        None
    }
}
