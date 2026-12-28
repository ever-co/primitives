// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use std::{fmt, str::FromStr};

const MAX_SAFE: i64 = 9_007_199_254_740_991;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AttemptStatus {
    Running,
    Succeeded,
    Failed,
    Cancelled,
    SkippedOverlap,
    SkippedPaused,
}

impl AttemptStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Running => "RUNNING",
            Self::Succeeded => "SUCCEEDED",
            Self::Failed => "FAILED",
            Self::Cancelled => "CANCELLED",
            Self::SkippedOverlap => "SKIPPED_OVERLAP",
            Self::SkippedPaused => "SKIPPED_PAUSED",
        }
    }
}

impl FromStr for AttemptStatus {
    type Err = AttemptError;

    fn from_str(status: &str) -> Result<Self, Self::Err> {
        match status {
            "RUNNING" => Ok(Self::Running),
            "SUCCEEDED" => Ok(Self::Succeeded),
            "FAILED" => Ok(Self::Failed),
            "CANCELLED" => Ok(Self::Cancelled),
            "SKIPPED_OVERLAP" => Ok(Self::SkippedOverlap),
            "SKIPPED_PAUSED" => Ok(Self::SkippedPaused),
            _ => Err(AttemptError::InvalidState),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct JobAttempt {
    pub status: AttemptStatus,
    pub attempt_count: i64,
    pub started_at_ms: Option<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AttemptEndRequest {
    Finish {
        status: AttemptStatus,
        finished_at_ms: i64,
        attempt_count: Option<i64>,
        /// A measured duration may include a fraction of a millisecond.
        duration_ms: Option<f64>,
    },
    Reclaim {
        observed_at_ms: i64,
        window_ms: i64,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AttemptChanges {
    pub status: AttemptStatus,
    pub finished_at_ms: i64,
    pub duration_ms: i64,
    pub attempt_count: i64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AttemptEndPlan {
    /// Compare all three fields together with the scoped row identity.
    pub expected: JobAttempt,
    pub changes: AttemptChanges,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AttemptError {
    InvalidState,
    InvalidTime,
}

impl AttemptError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidState => "JOB_EXECUTION_STATE_INVALID",
            Self::InvalidTime => "JOB_EXECUTION_TIME_INVALID",
        }
    }
}

impl fmt::Display for AttemptError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for AttemptError {}

fn safe(value: i64) -> bool {
    (-MAX_SAFE..=MAX_SAFE).contains(&value)
}

fn duration(start: Option<i64>, end: i64, stated: Option<f64>) -> Result<i64, AttemptError> {
    if !safe(end) {
        return Err(AttemptError::InvalidTime);
    }
    let ms = match stated {
        Some(value) if value.is_finite() && value >= 0.0 => {
            if value > MAX_SAFE as f64 {
                return Err(AttemptError::InvalidTime);
            }
            value as i64
        }
        // Both instants are bounded before subtraction, so their difference fits in i64.
        _ => start.map_or(0, |time| (end - time).max(0)),
    };
    if !safe(ms) {
        return Err(AttemptError::InvalidTime);
    }
    Ok(ms)
}

/// Compute the write to attempt. A live or undated attempt needs no reclaim.
pub fn plan_job_attempt_end(
    attempt: JobAttempt,
    request: AttemptEndRequest,
) -> Result<Option<AttemptEndPlan>, AttemptError> {
    use AttemptError::{InvalidState, InvalidTime};
    use AttemptStatus::{Cancelled, Running};
    if attempt.status != Running || !(1..=MAX_SAFE).contains(&attempt.attempt_count) {
        return Err(InvalidState);
    }
    if attempt.started_at_ms.is_some_and(|start| !safe(start)) {
        return Err(InvalidTime);
    }
    let changes = match request {
        AttemptEndRequest::Finish {
            status,
            finished_at_ms,
            attempt_count,
            duration_ms,
        } => {
            let count = attempt_count.unwrap_or(attempt.attempt_count);
            if status == Running || !(attempt.attempt_count..=MAX_SAFE).contains(&count) {
                return Err(InvalidState);
            }
            AttemptChanges {
                status,
                finished_at_ms,
                duration_ms: duration(attempt.started_at_ms, finished_at_ms, duration_ms)?,
                attempt_count: count,
            }
        }
        AttemptEndRequest::Reclaim {
            observed_at_ms,
            window_ms,
        } => {
            if !(1..=MAX_SAFE).contains(&window_ms) {
                return Err(InvalidTime);
            }
            let elapsed = duration(attempt.started_at_ms, observed_at_ms, None)?;
            if elapsed <= window_ms {
                return Ok(None);
            }
            AttemptChanges {
                status: Cancelled,
                finished_at_ms: observed_at_ms,
                duration_ms: elapsed,
                attempt_count: attempt.attempt_count,
            }
        }
    };
    Ok(Some(AttemptEndPlan {
        expected: attempt,
        changes,
    }))
}
