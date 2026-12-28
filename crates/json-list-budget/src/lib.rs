// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use std::fmt;

const LIMIT: i64 = 9_007_199_254_740_991;

/// The end from which to retain complete elements.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Keep {
    Head,
    Tail,
}

/// A nonempty half-open range and its complete compact array size in UTF-8 bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct JsonListRange {
    pub start: usize,
    pub end: usize,
    pub bytes: i64,
}

/// A count is invalid or an unbounded total cannot be represented.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ListError {
    InvalidInput,
    SizeOverflow,
}

impl ListError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => "JSON_LIST_INPUT_INVALID",
            Self::SizeOverflow => "JSON_LIST_SIZE_OVERFLOW",
        }
    }
}

impl fmt::Display for ListError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for ListError {}

/// Fit whole values from the requested end, allowing two brackets and one comma between values.
pub fn fit_json_list(
    sizes: &[i64],
    budget: Option<i64>,
    keep: Keep,
) -> Result<Option<JsonListRange>, ListError> {
    let limit = budget.unwrap_or(LIMIT);
    if !(0..=LIMIT).contains(&limit) || sizes.iter().any(|n| !(1..=LIMIT).contains(n)) {
        return Err(ListError::InvalidInput);
    }

    let mut bytes = 2;
    let mut count = 0;
    while count < sizes.len() {
        let index = match keep {
            Keep::Head => count,
            Keep::Tail => sizes.len() - count - 1,
        };
        let comma = i64::from(count > 0);
        if sizes[index] > limit - bytes - comma {
            if budget.is_none() {
                return Err(ListError::SizeOverflow);
            }
            break;
        }
        bytes += sizes[index] + comma;
        count += 1;
    }

    if count == 0 {
        return Ok(None);
    }
    let start = match keep {
        Keep::Head => 0,
        Keep::Tail => sizes.len() - count,
    };
    Ok(Some(JsonListRange {
        start,
        end: start + count,
        bytes,
    }))
}
