// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use std::fmt;

const MAX_SAFE: i64 = 9_007_199_254_740_991;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RetryPlan<'a> {
    /// Includes the original attempt.
    pub max_attempts: i64,
    /// The last value repeats until the budget runs out.
    pub delays_ms: &'a [i64],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RetryJitter {
    pub fraction: f64,
    pub sample: f64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RetryError {
    InvalidPlan,
    InvalidAttempt,
    InvalidJitter,
    DelayOverflow,
}

impl RetryError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidPlan => "RETRY_INVALID_PLAN",
            Self::InvalidAttempt => "RETRY_INVALID_ATTEMPT",
            Self::InvalidJitter => "RETRY_INVALID_JITTER",
            Self::DelayOverflow => "RETRY_DELAY_OVERFLOW",
        }
    }
}

impl fmt::Display for RetryError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for RetryError {}

/// Calculate a delay after a one-based failed attempt, returning None on exhaustion.
pub fn retry_delay_ms(
    plan: &RetryPlan<'_>,
    attempt: i64,
    jitter: Option<RetryJitter>,
) -> Result<Option<i64>, RetryError> {
    if !(1..=MAX_SAFE).contains(&plan.max_attempts)
        || (plan.max_attempts > 1 && plan.delays_ms.is_empty())
        || plan.delays_ms.iter().any(|d| !(0..=MAX_SAFE).contains(d))
    {
        return Err(RetryError::InvalidPlan);
    }
    if !(1..=MAX_SAFE).contains(&attempt) {
        return Err(RetryError::InvalidAttempt);
    }
    if jitter
        .is_some_and(|j| !(0.0..=1.0).contains(&j.fraction) || !(0.0..=1.0).contains(&j.sample))
    {
        return Err(RetryError::InvalidJitter);
    }
    if attempt >= plan.max_attempts {
        return Ok(None);
    }
    // A valid attempt can exceed usize on a 32-bit host. Repeat the last step there too.
    let base = *usize::try_from(attempt - 1)
        .ok()
        .and_then(|index| plan.delays_ms.get(index))
        .or_else(|| plan.delays_ms.last())
        .ok_or(RetryError::InvalidPlan)?;
    let Some(j) = jitter else {
        return Ok(Some(base));
    };
    let ms = base as f64;
    let delay = (ms + ms * j.fraction * (j.sample * 2.0 - 1.0)).round();
    if delay > MAX_SAFE as f64 {
        return Err(RetryError::DelayOverflow);
    }
    Ok(Some(delay as i64))
}
