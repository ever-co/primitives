// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

mod model;
pub use model::*;

use std::fmt;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SeriesError {
    InvalidInput,
    Inactive,
    ResetNotDue,
    NotForward,
    Exhausted,
}

impl SeriesError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => "SERIES_INVALID_INPUT",
            Self::Inactive => "SERIES_INACTIVE",
            Self::ResetNotDue => "SERIES_RESET_NOT_DUE",
            Self::NotForward => "SERIES_NOT_FORWARD",
            Self::Exhausted => "SERIES_EXHAUSTED",
        }
    }
}

impl fmt::Display for SeriesError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for SeriesError {}

const MAXIMUM: u32 = i32::MAX as u32;

fn instant(text: &str) -> bool {
    let bytes = text.as_bytes();
    // Require canonical milliseconds and reject leap seconds even if accepted by RFC 3339.
    bytes.len() == 24
        && text.is_ascii()
        && !text.starts_with("0000")
        && bytes[10] == b'T'
        && bytes[17] < b'6'
        && bytes[19] == b'.'
        && bytes[23] == b'Z'
        && OffsetDateTime::parse(text, &Rfc3339).is_ok()
}

fn validate(input: &SeriesInput) -> Result<(), SeriesError> {
    if input.next_value > MAXIMUM
        || !(1..=MAXIMUM).contains(&input.step)
        || input.padding > 1024
        || !instant(&input.at)
        || input.last_reset_at.as_deref().is_some_and(|s| !instant(s))
        || matches!(input.action, SeriesAction::Advance { target } if !(1..=MAXIMUM).contains(&target))
    {
        return Err(SeriesError::InvalidInput);
    }
    Ok(())
}

fn apply_period(input: &SeriesInput, counter: &mut SeriesCounter) -> Period {
    let at = &input.at;
    let boundary = match input.policy {
        ResetPolicy::Never => return Period::Unchanged,
        ResetPolicy::Yearly => format!("{}-01-01T00:00:00.000Z", &at[..4]),
        ResetPolicy::Monthly => format!("{}-01T00:00:00.000Z", &at[..7]),
        ResetPolicy::Daily => format!("{}T00:00:00.000Z", &at[..10]),
    };
    match &counter.last_reset_at {
        None => {
            counter.last_reset_at = Some(boundary);
            Period::Started
        }
        Some(previous) if previous < &boundary => {
            counter.next_value = 1;
            counter.last_reset_at = Some(format!("{}.000Z", &at[..19]));
            Period::Restarted
        }
        Some(_) => Period::Unchanged,
    }
}

/// Compute a plan from an immutable snapshot. The caller commits both replacement fields.
pub fn plan_number_series(input: &SeriesInput) -> Result<SeriesPlan, SeriesError> {
    validate(input)?;
    if !input.active && input.action == SeriesAction::Allocate {
        return Err(SeriesError::Inactive);
    }
    let observed = SeriesCounter {
        next_value: input.next_value,
        last_reset_at: input.last_reset_at.clone(),
    };
    let mut replacement = observed.clone();
    let period = apply_period(input, &mut replacement);
    let value = replacement.next_value;
    let issued = match input.action {
        SeriesAction::Reset => {
            if period != Period::Restarted {
                return Err(SeriesError::ResetNotDue);
            }
            None
        }
        SeriesAction::Advance { target } => {
            if target <= value {
                return Err(SeriesError::NotForward);
            }
            if target > MAXIMUM - input.step {
                return Err(SeriesError::Exhausted);
            }
            replacement.next_value = target;
            None
        }
        SeriesAction::Allocate => {
            if value > MAXIMUM - input.step {
                return Err(SeriesError::Exhausted);
            }
            replacement.next_value += input.step;
            let width = input.padding as usize;
            let formatted = format!("{}{value:0width$}", input.prefix);
            Some(Issued { value, formatted })
        }
    };
    Ok(SeriesPlan {
        observed,
        replacement,
        period,
        issued,
    })
}
