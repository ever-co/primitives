// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

pub use ever_pick_wave::PickLineStatus;
use serde::{Deserialize, Serialize};
use std::str::FromStr;

/// Signed millionths, encoded as a normalized decimal string.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct LineAmount(i128);

impl FromStr for LineAmount {
    type Err = &'static str;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        const INVALID: &str = "invalid pick line amount";
        let negative = text.starts_with('-');
        let digits = text.strip_prefix('-').unwrap_or(text);
        let (whole, fraction) = digits.split_once('.').ok_or(INVALID)?;
        if !(1..=14).contains(&whole.len())
            || (whole.len() > 1 && whole.starts_with('0'))
            || fraction.len() != 6
            || !whole
                .bytes()
                .chain(fraction.bytes())
                .all(|b| b.is_ascii_digit())
        {
            return Err(INVALID);
        }
        let value = whole.parse::<i128>().map_err(|_| INVALID)? * 1_000_000
            + fraction.parse::<i128>().map_err(|_| INVALID)?;
        if negative && value == 0 {
            return Err(INVALID);
        }
        Ok(Self(if negative { -value } else { value }))
    }
}

impl TryFrom<String> for LineAmount {
    type Error = &'static str;
    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<LineAmount> for String {
    fn from(amount: LineAmount) -> Self {
        let abs = amount.0.abs();
        let sign = if amount.0 < 0 { "-" } else { "" };
        format!("{sign}{}.{:06}", abs / 1_000_000, abs % 1_000_000)
    }
}

/// A strictly positive request.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(try_from = "LineAmount", into = "LineAmount")]
pub struct RequestedQuantity(LineAmount);

impl TryFrom<LineAmount> for RequestedQuantity {
    type Error = &'static str;
    fn try_from(value: LineAmount) -> Result<Self, Self::Error> {
        if value.0 <= 0 {
            return Err("expected a positive quantity");
        }
        Ok(Self(value))
    }
}

impl From<RequestedQuantity> for LineAmount {
    fn from(value: RequestedQuantity) -> Self {
        value.0
    }
}

impl FromStr for RequestedQuantity {
    type Err = &'static str;
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::try_from(text.parse::<LineAmount>()?)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum PickLineRequest {
    Pick {
        status: PickLineStatus,
        requested: RequestedQuantity,
        amount: LineAmount,
    },
    Substitute {
        status: PickLineStatus,
        requested: RequestedQuantity,
        amount: LineAmount,
        #[serde(rename = "hasVariant")]
        has_variant: bool,
    },
    Skip {
        status: PickLineStatus,
        requested: RequestedQuantity,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PickLineRefusal {
    PickLineHasOutcome,
    PickNegativeQuantity,
    PickOverQuantity,
    PickInvalidSubstitution,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PickLineDecision {
    Pick {
        next: PickLineStatus,
        picked: LineAmount,
        short: LineAmount,
    },
    Substitute {
        next: PickLineStatus,
        substitute: LineAmount,
    },
    Skip {
        next: PickLineStatus,
        short: LineAmount,
    },
    Refused {
        reason: PickLineRefusal,
    },
}

/// Return only the fields to record. The caller handles stock and any remaining obligation.
#[must_use]
pub fn decide_pick_line(request: &PickLineRequest) -> PickLineDecision {
    use PickLineRefusal::{
        PickInvalidSubstitution, PickLineHasOutcome, PickNegativeQuantity, PickOverQuantity,
    };
    use PickLineStatus::{Pending, Picked, Short, Skipped};
    let refuse = |reason| PickLineDecision::Refused { reason };
    match *request {
        PickLineRequest::Pick {
            status,
            requested,
            amount,
        } => {
            let target = LineAmount::from(requested);
            if amount.0 < 0 {
                return refuse(PickNegativeQuantity);
            }
            if amount.0 > target.0 {
                return refuse(PickOverQuantity);
            }
            if status != Pending {
                return refuse(PickLineHasOutcome);
            }
            PickLineDecision::Pick {
                next: if amount == target { Picked } else { Short },
                picked: amount,
                short: LineAmount(target.0 - amount.0),
            }
        }
        PickLineRequest::Substitute {
            status,
            requested,
            amount,
            has_variant,
        } => {
            if status != Pending {
                return refuse(PickLineHasOutcome);
            }
            if !has_variant || amount.0 <= 0 {
                return refuse(PickInvalidSubstitution);
            }
            if amount.0 > LineAmount::from(requested).0 {
                return refuse(PickOverQuantity);
            }
            PickLineDecision::Substitute {
                next: Picked,
                substitute: amount,
            }
        }
        PickLineRequest::Skip {
            status: Pending,
            requested,
        } => PickLineDecision::Skip {
            next: Skipped,
            short: requested.into(),
        },
        PickLineRequest::Skip { .. } => refuse(PickLineHasOutcome),
    }
}
