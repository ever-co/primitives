// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

pub use ever_pick_wave::{PickLineStatus, PickListStatus};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PickListCounts {
    pub line_count: usize,
    pub picked_count: usize,
    pub short_count: usize,
    pub pending_count: usize,
}

// An omitted field defers the read. An explicit null is a decoding error.
fn supplied<'de, D: serde::Deserializer<'de>>(
    input: D,
) -> Result<Option<Vec<PickLineStatus>>, D::Error> {
    Vec::deserialize(input).map(Some)
}

/// Use None for unread lines and Some(vec![]) for a known empty list.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum PickListRequest {
    Assign {
        status: PickListStatus,
        #[serde(rename = "hasPicker")]
        has_picker: bool,
    },
    Start {
        status: PickListStatus,
    },
    Complete {
        status: PickListStatus,
        #[serde(
            default,
            deserialize_with = "supplied",
            skip_serializing_if = "Option::is_none"
        )]
        lines: Option<Vec<PickLineStatus>>,
    },
    Cancel {
        status: PickListStatus,
        #[serde(
            default,
            deserialize_with = "supplied",
            skip_serializing_if = "Option::is_none"
        )]
        lines: Option<Vec<PickLineStatus>>,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "reason", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PickListRefusal {
    PickListIllegalTransition,
    PickListNoPicker,
    PickLinePending { count: usize },
    PickListHasPicks { count: usize },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "need")]
pub enum PickListRead {
    #[serde(rename = "lines")]
    Lines,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "next", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PickListMove {
    Assigned,
    InProgress,
    Picked { counts: PickListCounts },
    Canceled,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PickListDecision {
    Need(PickListRead),
    Allowed(PickListMove),
    Refused(PickListRefusal),
}

/// A short pick contributes to both the picked and short counters.
#[must_use]
pub fn count_pick_list_lines(lines: &[PickLineStatus]) -> PickListCounts {
    let mut counts = PickListCounts {
        line_count: lines.len(),
        ..PickListCounts::default()
    };
    for state in lines {
        match state {
            PickLineStatus::Pending => counts.pending_count += 1,
            PickLineStatus::Picked => counts.picked_count += 1,
            PickLineStatus::Short => {
                counts.picked_count += 1;
                counts.short_count += 1;
            }
            PickLineStatus::Skipped => counts.short_count += 1,
            PickLineStatus::Canceled => {}
        }
    }
    counts
}

/// Decide one list move. The host owns picker checks, parent updates and events.
#[must_use]
pub fn decide_pick_list(request: &PickListRequest) -> PickListDecision {
    use PickListDecision::{Allowed, Need, Refused};
    use PickListRefusal::*;
    use PickListRequest::*;
    use PickListStatus::{Assigned, InProgress, Pending};

    match request {
        Assign {
            status: Pending,
            has_picker,
        } => {
            if *has_picker {
                Allowed(PickListMove::Assigned)
            } else {
                Refused(PickListNoPicker)
            }
        }
        Start {
            status: Pending | Assigned,
        } => Allowed(PickListMove::InProgress),
        Complete {
            status: Pending | Assigned | InProgress,
            lines,
        }
        | Cancel {
            status: Pending | Assigned | InProgress,
            lines,
        } => {
            let Some(lines) = lines else {
                return Need(PickListRead::Lines);
            };
            let counts = count_pick_list_lines(lines);
            if matches!(request, Complete { .. }) {
                if counts.pending_count > 0 {
                    return Refused(PickLinePending {
                        count: counts.pending_count,
                    });
                }
                return Allowed(PickListMove::Picked { counts });
            }
            let count = counts.line_count - counts.pending_count;
            if count > 0 {
                Refused(PickListHasPicks { count })
            } else {
                Allowed(PickListMove::Canceled)
            }
        }
        _ => Refused(PickListIllegalTransition),
    }
}
