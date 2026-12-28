// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use std::{collections::HashSet, fmt};

const MAX_SAFE: i64 = 9_007_199_254_740_991;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OutboxCandidate<'a> {
    /// Effective partition key within a host-scoped snapshot.
    pub partition: &'a str,
    /// Unix milliseconds. None means the Unix epoch.
    pub available_at_ms: Option<i64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SelectionError {
    InvalidLimit,
    InvalidTime,
}

impl SelectionError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidLimit => "OUTBOX_LIMIT_INVALID",
            Self::InvalidTime => "OUTBOX_TIME_INVALID",
        }
    }
}

impl fmt::Display for SelectionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for SelectionError {}

fn check_time(ms: i64) -> Result<(), SelectionError> {
    if !(-MAX_SAFE..=MAX_SAFE).contains(&ms) {
        return Err(SelectionError::InvalidTime);
    }
    Ok(())
}

/// Select due head positions. Input order determines priority and each partition's first row.
pub fn select_outbox_heads(
    candidates: &[OutboxCandidate<'_>],
    limit: i64,
    now_ms: i64,
) -> Result<Vec<usize>, SelectionError> {
    if !(0..=MAX_SAFE).contains(&limit) {
        return Err(SelectionError::InvalidLimit);
    }
    check_time(now_ms)?;
    let mut remaining = limit;
    let mut seen = HashSet::new();
    let mut selected = Vec::new();
    for (index, row) in candidates.iter().enumerate() {
        let due = row.available_at_ms.unwrap_or(0);
        check_time(due)?;
        // Record even a held head before considering its successors.
        if remaining > 0 && seen.insert(row.partition) && due <= now_ms {
            selected.push(index);
            remaining -= 1;
        }
    }
    Ok(selected)
}
