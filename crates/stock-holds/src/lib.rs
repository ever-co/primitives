// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use serde::{Deserialize, Deserializer, Serialize};
use std::fmt;

/// One location, one item and one unit of measure.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockHoldLevel {
    pub on_hand: String,
    pub reserved: String,
    pub safety_stock: String,
    pub is_unlimited: bool,
    pub allow_backorder: bool,
    /// Only an explicit null means uncapped. Zero forbids any excess.
    #[serde(deserialize_with = "limit")]
    pub backorder_limit: Option<String>,
}

// Require the field on the wire. An omitted cap must not grant an uncapped hold.
fn limit<'de, D: Deserializer<'de>>(input: D) -> Result<Option<String>, D::Error> {
    Option::deserialize(input)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum StockHoldStage {
    Preview,
    Locked,
    LockedAllowNegative,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StockHoldDecision {
    Permitted,
    InsufficientAvailable,
    BackorderLimitExceeded,
    NegativeOnHand,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StockHoldError;

impl StockHoldError {
    pub const fn code(self) -> &'static str {
        "STOCK_HOLD_INVALID_INPUT"
    }
}

impl fmt::Display for StockHoldError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for StockHoldError {}

fn units(text: &str, signed: bool) -> Result<i128, StockHoldError> {
    if text.len() > 22 {
        return Err(StockHoldError);
    }
    let negative = signed && text.starts_with('-');
    let digits = if negative { &text[1..] } else { text };
    let (whole, fraction) = match digits.split_once('.') {
        Some((_, "")) => return Err(StockHoldError),
        Some(parts) => parts,
        None => (digits, ""),
    };
    if whole.is_empty()
        || whole.len() > 14
        || (whole.len() > 1 && whole.starts_with('0'))
        || fraction.len() > 6
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return Err(StockHoldError);
    }
    // Twenty digits per input and at most four operands fit in a signed 128-bit integer.
    let mut count = 0i128;
    for digit in whole.bytes().chain(fraction.bytes()) {
        count = count * 10 + i128::from(digit - b'0');
    }
    for _ in fraction.len()..6 {
        count *= 10;
    }
    if negative && count == 0 {
        return Err(StockHoldError);
    }
    Ok(if negative { -count } else { count })
}

/// Evaluate one new hold. The request can tighten, but never expand, the level's permission.
pub fn check_stock_hold(
    level: Option<&StockHoldLevel>,
    requested: &str,
    stage: StockHoldStage,
    require_stock: bool,
) -> Result<StockHoldDecision, StockHoldError> {
    use StockHoldDecision::*;
    let amount = units(requested, false)?;
    if amount == 0 {
        return Err(StockHoldError);
    }
    let Some(level) = level else {
        return Ok(InsufficientAvailable);
    };
    let stock = units(&level.on_hand, true)?;
    let needed = units(&level.reserved, false)? + amount;
    let sellable = stock - units(&level.safety_stock, false)?;
    let limit = level
        .backorder_limit
        .as_deref()
        .map(|value| units(value, false))
        .transpose()?;
    if level.is_unlimited {
        return Ok(Permitted);
    }
    if require_stock || !level.allow_backorder {
        return Ok(if needed > sellable {
            InsufficientAvailable
        } else {
            Permitted
        });
    }
    if stage == StockHoldStage::Locked && stock < 0 {
        return Ok(NegativeOnHand);
    }
    let basis = if stage == StockHoldStage::Preview {
        sellable
    } else {
        stock.max(0)
    };
    Ok(if limit.is_some_and(|cap| needed - basis > cap) {
        BackorderLimitExceeded
    } else {
        Permitted
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReservedStockError {
    InvalidInput,
    Underflow,
    Overflow,
}

impl ReservedStockError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => StockHoldError.code(),
            Self::Underflow => "STOCK_HOLD_UNDERFLOW",
            Self::Overflow => "STOCK_HOLD_OVERFLOW",
        }
    }
}

impl fmt::Display for ReservedStockError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for ReservedStockError {}

/// Apply a signed delta to a reserved total after the host has authorized the change.
pub fn adjust_reserved_stock(reserved: &str, delta: &str) -> Result<String, ReservedStockError> {
    let before = units(reserved, false).map_err(|_| ReservedStockError::InvalidInput)?;
    let change = units(delta, true).map_err(|_| ReservedStockError::InvalidInput)?;
    let total = before + change;
    if total < 0 {
        return Err(ReservedStockError::Underflow);
    }
    if total >= 10_i128.pow(20) {
        return Err(ReservedStockError::Overflow);
    }
    Ok(format!("{}.{:06}", total / 1_000_000, total % 1_000_000))
}
