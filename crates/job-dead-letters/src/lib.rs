// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use std::fmt;

const MAX_SAFE: i64 = 9_007_199_254_740_991;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeadLetterStatus {
    New,
    Replayed,
    Discarded,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DeadLetterSnapshot {
    pub status: DeadLetterStatus,
    /// Set for every stored payload except null or an absent value.
    pub has_payload: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeadLetterDecision<'a> {
    Replay {
        at_ms: i64,
        actor_id: Option<&'a str>,
        replayed_job_id: Option<&'a str>,
    },
    Discard {
        at_ms: i64,
        actor_id: Option<&'a str>,
        reason: &'a str,
        /// Count UTF-16 code units after trimming the reason.
        max_reason_units: i64,
    },
}

/// Compare this condition along with the scoped identity of the original failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeadLetterCondition {
    New,
    NewWithPayload,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeadLetterChanges<'a> {
    Replayed {
        replayed_at_ms: i64,
        replayed_by_user_id: Option<&'a str>,
    },
    Discarded {
        discarded_at_ms: i64,
        discarded_reason: &'a str,
    },
}

/// Merge only the named key, preserving unrelated metadata.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MetadataPatch<'a> {
    Unchanged,
    ReplayedJobId(&'a str),
    DiscardedByUserId(&'a str),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DeadLetterPlan<'a> {
    pub expected: DeadLetterCondition,
    pub changes: DeadLetterChanges<'a>,
    pub metadata_patch: MetadataPatch<'a>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeadLetterError {
    InvalidState,
    InvalidTime,
    InvalidText,
}

impl DeadLetterError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidState => "JOB_DEAD_LETTER_STATE_INVALID",
            Self::InvalidTime => "JOB_DEAD_LETTER_TIME_INVALID",
            Self::InvalidText => "JOB_DEAD_LETTER_TEXT_INVALID",
        }
    }
}

impl fmt::Display for DeadLetterError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for DeadLetterError {}

fn trimmed(text: &str) -> &str {
    // ECMAScript includes the byte order mark and excludes next line.
    text.trim_matches(|c: char| c == '\u{feff}' || (c != '\u{85}' && c.is_whitespace()))
}

fn check_id(id: Option<&str>) -> Result<(), DeadLetterError> {
    if id.is_some_and(|v| v.is_empty() || trimmed(v) != v) {
        return Err(DeadLetterError::InvalidText);
    }
    Ok(())
}

fn reason_prefix(reason: &str, limit: i64) -> Result<&str, DeadLetterError> {
    if !(1..=MAX_SAFE).contains(&limit) {
        return Err(DeadLetterError::InvalidText);
    }
    let text = trimmed(reason);
    if text.is_empty() {
        return Err(DeadLetterError::InvalidState);
    }
    let mut remaining = limit;
    for (offset, scalar) in text.char_indices() {
        if remaining == 0 {
            return Ok(&text[..offset]);
        }
        remaining -= scalar.len_utf16() as i64;
        if remaining < 0 {
            return Err(DeadLetterError::InvalidText);
        }
    }
    Ok(text)
}

/// Plan a terminal ledger update using the caller's timestamp and normalized identifiers.
pub fn plan_dead_letter_decision(
    snapshot: DeadLetterSnapshot,
    decision: DeadLetterDecision<'_>,
) -> Result<DeadLetterPlan<'_>, DeadLetterError> {
    use DeadLetterDecision::{Discard, Replay};
    if snapshot.status != DeadLetterStatus::New
        || (matches!(decision, Replay { .. }) && !snapshot.has_payload)
    {
        return Err(DeadLetterError::InvalidState);
    }
    let (at_ms, actor_id) = match decision {
        Replay {
            at_ms, actor_id, ..
        }
        | Discard {
            at_ms, actor_id, ..
        } => (at_ms, actor_id),
    };
    if !(-MAX_SAFE..=MAX_SAFE).contains(&at_ms) {
        return Err(DeadLetterError::InvalidTime);
    }
    check_id(actor_id)?;
    match decision {
        Replay {
            replayed_job_id, ..
        } => {
            check_id(replayed_job_id)?;
            Ok(DeadLetterPlan {
                expected: DeadLetterCondition::NewWithPayload,
                changes: DeadLetterChanges::Replayed {
                    replayed_at_ms: at_ms,
                    replayed_by_user_id: actor_id,
                },
                metadata_patch: replayed_job_id
                    .map_or(MetadataPatch::Unchanged, MetadataPatch::ReplayedJobId),
            })
        }
        Discard {
            reason,
            max_reason_units,
            ..
        } => Ok(DeadLetterPlan {
            expected: DeadLetterCondition::New,
            changes: DeadLetterChanges::Discarded {
                discarded_at_ms: at_ms,
                discarded_reason: reason_prefix(reason, max_reason_units)?,
            },
            metadata_patch: actor_id
                .map_or(MetadataPatch::Unchanged, MetadataPatch::DiscardedByUserId),
        }),
    }
}
