// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use std::fmt;

/// Largest unit count shared by every supported runtime.
pub const MAX_UNITS: i64 = 9_007_199_254_740_991;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QuantityError {
    InvalidScale,
    InvalidQuantity,
    InvalidBalance,
    InvalidAction,
    Unavailable,
    HoldMissing,
}

impl QuantityError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidScale => "INVALID_SCALE",
            Self::InvalidQuantity => "INVALID_QUANTITY",
            Self::InvalidBalance => "INVALID_BALANCE",
            Self::InvalidAction => "INVALID_ACTION",
            Self::Unavailable => "UNAVAILABLE",
            Self::HoldMissing => "HOLD_MISSING",
        }
    }
}

impl fmt::Display for QuantityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for QuantityError {}

fn checked_scale(scale: i32) -> Result<usize, QuantityError> {
    usize::try_from(scale)
        .ok()
        .filter(|n| *n <= 12)
        .ok_or(QuantityError::InvalidScale)
}

/// Parse unsigned decimal text without rounding or using a binary float.
pub fn to_base_units(value: &str, scale: i32) -> Result<i64, QuantityError> {
    let places = checked_scale(scale)?;
    // No valid input needs more than sixteen digits and a decimal point.
    if value.len() > 17 {
        return Err(QuantityError::InvalidQuantity);
    }
    let (whole, fraction) = match value.split_once('.') {
        Some((_, "")) => return Err(QuantityError::InvalidQuantity),
        Some(parts) => parts,
        None => (value, ""),
    };
    if whole.is_empty() || (whole.len() > 1 && whole.starts_with('0')) || fraction.len() > places {
        return Err(QuantityError::InvalidQuantity);
    }

    let mut units = 0;
    for digit in whole
        .bytes()
        .chain(fraction.bytes())
        .chain(std::iter::repeat_n(b'0', places - fraction.len()))
    {
        if !digit.is_ascii_digit() {
            return Err(QuantityError::InvalidQuantity);
        }
        // The previous iteration bounded units at MAX_UNITS, so this always fits i64.
        units = units * 10 + i64::from(digit - b'0');
        if units > MAX_UNITS {
            return Err(QuantityError::InvalidQuantity);
        }
    }
    Ok(units)
}

/// Render the exact count with a fixed number of decimal places.
pub fn from_base_units(units: i64, scale: i32) -> Result<String, QuantityError> {
    let places = checked_scale(scale)?;
    if !(0..=MAX_UNITS).contains(&units) {
        return Err(QuantityError::InvalidQuantity);
    }
    let width = places + 1;
    let mut text = format!("{units:0width$}");
    if places != 0 {
        text.insert(text.len() - places, '.');
    }
    Ok(text)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StockBalance {
    pub on_hand: i64,
    pub held: i64,
    pub protected: i64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StockChange {
    Hold(i64),
    Release(i64),
    Consume(i64),
}

impl StockChange {
    /// Decode an action pair: kind first, then the positive unit count. A pair
    /// outside the contract is refused here, so no action carries a count that
    /// its application would have to reject.
    pub fn new(kind: &str, units: i64) -> Result<Self, QuantityError> {
        let change = match kind {
            "hold" => Self::Hold(units),
            "release" => Self::Release(units),
            "consume" => Self::Consume(units),
            _ => return Err(QuantityError::InvalidAction),
        };
        if !(1..=MAX_UNITS).contains(&units) {
            return Err(QuantityError::InvalidQuantity);
        }
        Ok(change)
    }

    /// The pair this action was decoded from, as the stock operations take it.
    const fn pair(self) -> (&'static str, i64) {
        match self {
            Self::Hold(units) => ("hold", units),
            Self::Release(units) => ("release", units),
            Self::Consume(units) => ("consume", units),
        }
    }

    /// Apply an action `new` has already decoded. The starting tuple is checked
    /// first here as well, so a balance defect outranks the action's own defect.
    pub fn apply(self, balance: StockBalance) -> Result<StockBalance, QuantityError> {
        apply_stock_change(balance, self)
    }
}

/// Check the stock invariant before subtracting any counts.
pub fn available_units(balance: StockBalance) -> Result<i64, QuantityError> {
    let StockBalance {
        on_hand,
        held,
        protected,
    } = balance;
    if ![on_hand, held, protected]
        .into_iter()
        .all(|n| (0..=MAX_UNITS).contains(&n))
        || held > on_hand - protected
    {
        return Err(QuantityError::InvalidBalance);
    }
    Ok(on_hand - held - protected)
}

/// Apply a typed change. Directly constructed variants get the same validation
/// as incoming action pairs, including the starting balance check.
pub fn apply_stock_change(
    balance: StockBalance,
    change: StockChange,
) -> Result<StockBalance, QuantityError> {
    apply_stock_action(balance, change.pair())
}

/// Compute a new balance for one eligible action, supplied as the pair
/// `[kind, units]`. The starting tuple is the first stage and the action pair is
/// the second, so an action that is malformed as well is answered with
/// `INVALID_BALANCE`, never with the action's own code. The caller verifies the
/// specific hold.
pub fn apply_stock_action(
    balance: StockBalance,
    action: (&str, i64),
) -> Result<StockBalance, QuantityError> {
    let free = available_units(balance)?;
    let change = StockChange::new(action.0, action.1)?;
    let mut next = balance;
    match change {
        StockChange::Hold(n) if n > free => return Err(QuantityError::Unavailable),
        StockChange::Hold(n) => next.held += n,
        StockChange::Release(n) | StockChange::Consume(n) if n > balance.held => {
            return Err(QuantityError::HoldMissing);
        }
        StockChange::Release(n) => next.held -= n,
        StockChange::Consume(n) => {
            next.held -= n;
            next.on_hand -= n;
        }
    }
    Ok(next)
}

/// Apply typed changes in order, preserving the first error and checking even an empty plan.
pub fn plan_stock_changes(
    balance: StockBalance,
    changes: &[StockChange],
) -> Result<StockBalance, QuantityError> {
    apply_pairs(balance, changes.iter().copied().map(StockChange::pair))
}

/// Apply raw actions in order. Decode each pair only when it is reached, so a
/// malformed later pair cannot hide an earlier balance or stock error.
pub fn plan_stock_actions(
    balance: StockBalance,
    actions: &[(&str, i64)],
) -> Result<StockBalance, QuantityError> {
    apply_pairs(balance, actions.iter().copied())
}

fn apply_pairs<'a>(
    balance: StockBalance,
    mut actions: impl Iterator<Item = (&'a str, i64)>,
) -> Result<StockBalance, QuantityError> {
    available_units(balance)?;
    actions.try_fold(balance, apply_stock_action)
}
