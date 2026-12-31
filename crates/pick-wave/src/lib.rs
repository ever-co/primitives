// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use serde::{Deserialize, Serialize};

// A state must be a string. The default enum decoder also accepts tagged objects.
macro_rules! states {
    ($name:ident { $($state:ident => $text:literal),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
        pub enum $name {
            $(#[serde(rename = $text)] $state),+
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
                match String::deserialize(input)?.as_str() {
                    $($text => Ok(Self::$state),)+
                    _ => Err(serde::de::Error::custom(concat!("invalid ", stringify!($name)))),
                }
            }
        }
    };
}

states!(PickWaveStatus {
    Draft => "DRAFT",
    Released => "RELEASED",
    InProgress => "IN_PROGRESS",
    Picked => "PICKED",
    PartiallyPicked => "PARTIALLY_PICKED",
    Closed => "CLOSED",
    Canceled => "CANCELED",
});

states!(PickListStatus {
    Pending => "PENDING",
    Assigned => "ASSIGNED",
    InProgress => "IN_PROGRESS",
    Picked => "PICKED",
    Canceled => "CANCELED",
});

states!(PickLineStatus {
    Pending => "PENDING",
    Picked => "PICKED",
    Short => "SHORT",
    Skipped => "SKIPPED",
    Canceled => "CANCELED",
});

// Omitted fields defer a read. Explicit null and non-array values are malformed.
fn supplied<'de, D, T>(input: D) -> Result<Option<Vec<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Vec::<T>::deserialize(input).map(Some)
}

/// One fact per row, including canceled rows, from a single scoped snapshot.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum PickWaveRequest {
    Release {
        status: PickWaveStatus,
        #[serde(
            default,
            deserialize_with = "supplied",
            skip_serializing_if = "Option::is_none"
        )]
        binned: Option<Vec<bool>>,
    },
    Start {
        status: PickWaveStatus,
    },
    Complete {
        status: PickWaveStatus,
        #[serde(
            default,
            deserialize_with = "supplied",
            skip_serializing_if = "Option::is_none"
        )]
        lists: Option<Vec<PickListStatus>>,
        #[serde(
            default,
            deserialize_with = "supplied",
            skip_serializing_if = "Option::is_none"
        )]
        lines: Option<Vec<PickLineStatus>>,
    },
    CloseShort {
        status: PickWaveStatus,
    },
    Close {
        status: PickWaveStatus,
        #[serde(
            default,
            deserialize_with = "supplied",
            skip_serializing_if = "Option::is_none"
        )]
        lists: Option<Vec<PickListStatus>>,
    },
    Cancel {
        status: PickWaveStatus,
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
pub enum PickWaveRefusal {
    WaveIllegalTransition,
    WaveNoList,
    PickLineUnbinned { count: usize },
    PickListOpen { count: usize },
    PickListHasPicks { count: usize },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PickWaveFacts {
    Binned,
    Lists,
    Lines,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PickWaveDecision {
    Need { need: PickWaveFacts },
    Allowed { next: PickWaveStatus },
    Refused(PickWaveRefusal),
}

fn open_lists(lists: &[PickListStatus]) -> usize {
    lists
        .iter()
        .filter(|status| !matches!(status, PickListStatus::Picked | PickListStatus::Canceled))
        .count()
}

/// Request missing facts or decide one move. The caller checks the revision and owns every write.
#[must_use]
pub fn decide_pick_wave(request: &PickWaveRequest) -> PickWaveDecision {
    use PickWaveDecision::{Allowed, Need, Refused};
    use PickWaveRefusal::*;
    use PickWaveRequest::*;
    use PickWaveStatus::*;

    match request {
        Release {
            status: Draft,
            binned,
        } => {
            let Some(binned) = binned else {
                return Need {
                    need: PickWaveFacts::Binned,
                };
            };
            let count = binned.iter().filter(|&&assigned| !assigned).count();
            if count > 0 {
                Refused(PickLineUnbinned { count })
            } else {
                Allowed { next: Released }
            }
        }
        Start { status: Released } => Allowed { next: InProgress },
        Complete {
            status: InProgress,
            lists,
            lines,
        } => {
            let Some(lists) = lists else {
                return Need {
                    need: PickWaveFacts::Lists,
                };
            };
            if lists.is_empty() {
                return Refused(WaveNoList);
            }
            let count = open_lists(lists);
            if count > 0 {
                return Refused(PickListOpen { count });
            }
            let Some(lines) = lines else {
                return Need {
                    need: PickWaveFacts::Lines,
                };
            };
            let partial = lines
                .iter()
                .any(|line| matches!(line, PickLineStatus::Short | PickLineStatus::Skipped));
            Allowed {
                next: if partial { PartiallyPicked } else { Picked },
            }
        }
        CloseShort {
            status: Draft | Released | InProgress | Picked | PartiallyPicked,
        } => Allowed {
            next: PartiallyPicked,
        },
        Close {
            status: Picked | PartiallyPicked,
            lists,
        } => {
            let Some(lists) = lists else {
                return Need {
                    need: PickWaveFacts::Lists,
                };
            };
            let count = open_lists(lists);
            if count > 0 {
                Refused(PickListOpen { count })
            } else {
                Allowed { next: Closed }
            }
        }
        Cancel {
            status: Draft | Released | InProgress,
            lines,
        } => {
            let Some(lines) = lines else {
                return Need {
                    need: PickWaveFacts::Lines,
                };
            };
            let count = lines
                .iter()
                .filter(|line| {
                    matches!(
                        line,
                        PickLineStatus::Picked | PickLineStatus::Short | PickLineStatus::Skipped
                    )
                })
                .count();
            if count > 0 {
                Refused(PickListHasPicks { count })
            } else {
                Allowed { next: Canceled }
            }
        }
        _ => Refused(WaveIllegalTransition),
    }
}
