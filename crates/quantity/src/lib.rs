// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use std::cmp::Ordering;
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

/// A unit count an arithmetic operation carries. `to_base_units` hands one over
/// and `from_base_units` takes one back; arithmetic takes and returns the same
/// kind of count. Stock counts stay unsigned - the stock contract refuses a
/// negative before any arithmetic runs - while arithmetic spans `-MAX_UNITS`
/// through `MAX_UNITS`, because a reversal, a write-off and a difference between
/// two levels are quantities the products already write.
fn checked_count(units: i64) -> Result<i64, QuantityError> {
    if (-MAX_UNITS..=MAX_UNITS).contains(&units) {
        Ok(units)
    } else {
        Err(QuantityError::InvalidQuantity)
    }
}

/// Whether a total of two in-range counts is one the contract can publish.
/// Two counts of `2^53 - 1` add to `18014398509481982`, which is outside the
/// range even though it still fits `i64`, so every fold is checked.
fn within_range(total: i64) -> Option<i64> {
    if (-MAX_UNITS..=MAX_UNITS).contains(&total) {
        Some(total)
    } else {
        None
    }
}

/// Add two unit counts. A total outside `-MAX_UNITS` through `MAX_UNITS` is
/// refused with `INVALID_QUANTITY`; it is never wrapped, narrowed or rounded.
pub fn add(left: i64, right: i64) -> Result<i64, QuantityError> {
    let left = checked_count(left)?;
    let right = checked_count(right)?;
    left.checked_add(right)
        .and_then(within_range)
        .ok_or(QuantityError::InvalidQuantity)
}

/// Take each unit count of a list from the first one, in order. An empty list is
/// the identity, so `subtract(total, &[])` is `total`. A result below
/// `-MAX_UNITS` or above `MAX_UNITS` is refused with `INVALID_QUANTITY`; a
/// negative result inside the range is an answer, not a failure, and the caller
/// that owns a stock floor refuses it at the stock boundary.
pub fn subtract(minuend: i64, subtrahends: &[i64]) -> Result<i64, QuantityError> {
    let mut rest = checked_count(minuend)?;
    for subtrahend in subtrahends {
        rest = rest
            .checked_sub(checked_count(*subtrahend)?)
            .and_then(within_range)
            .ok_or(QuantityError::InvalidQuantity)?;
    }
    Ok(rest)
}

/// Add a list of unit counts. `sum(&[])` is zero, the same start a fold uses.
/// The running total is kept inside the contract at every step, so a long list
/// never produces an intermediate wider than the result the runtime can publish.
pub fn sum(values: &[i64]) -> Result<i64, QuantityError> {
    let mut total: i64 = 0;
    for value in values {
        total = total
            .checked_add(checked_count(*value)?)
            .and_then(within_range)
            .ok_or(QuantityError::InvalidQuantity)?;
    }
    Ok(total)
}

/// Order two unit counts: -1 when the first is smaller, 0 when they are equal,
/// 1 when it is larger.
pub fn compare(left: i64, right: i64) -> Result<i8, QuantityError> {
    let left = checked_count(left)?;
    let right = checked_count(right)?;
    Ok(match left.cmp(&right) {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    })
}

/// Turn a unit count into the same amount in the opposite direction. The range is
/// symmetric, so the answer of an in-range input is always in range, and
/// `negate(negate(value))` is `value`.
pub fn negate(value: i64) -> Result<i64, QuantityError> {
    Ok(-checked_count(value)?)
}

/// Whether a ratio denominator is one an operation can use: a unit count above zero.
/// The published code set names no refusal of its own for a divisor the operation
/// cannot use, so dividing by zero is `INVALID_QUANTITY`; the draft records that as a
/// decision rather than inventing a seventh code.
fn checked_divisor(parts: i64) -> Result<i64, QuantityError> {
    let parts = checked_count(parts)?;
    if parts > 0 {
        Ok(parts)
    } else {
        Err(QuantityError::InvalidQuantity)
    }
}

/// Whether a product measured on `i128` is a count the contract can publish. A
/// ratio product reaches `(2^53 - 1)^2 = 81129638414606663680000205281`, which fits
/// `i128` (its largest value is `170141183460469231731687303715884105727`), so the
/// intermediate never wraps and only the published range is left to check.
fn within_product(total: i128) -> Option<i64> {
    let max = i128::from(MAX_UNITS);
    if (-max..=max).contains(&total) {
        Some(total as i64)
    } else {
        None
    }
}

/// Scale a unit count by the exact ratio `numerator / denominator`, and answer only
/// when the division is exact. A ratio that leaves a remainder is a result the given
/// precision cannot state, so it is refused with `INVALID_QUANTITY` rather than
/// rounded: the kit does not pick a rounding direction, because the caller is the one
/// that knows the scale and the direction it wants. A product or a quotient outside
/// `-MAX_UNITS` through `MAX_UNITS` is the same refusal.
pub fn multiply_ratio(value: i64, numerator: i64, denominator: i64) -> Result<i64, QuantityError> {
    let value = i128::from(checked_count(value)?);
    let numerator = i128::from(checked_count(numerator)?);
    let denominator = i128::from(checked_divisor(denominator)?);
    let product = value * numerator;
    if product % denominator != 0 {
        return Err(QuantityError::InvalidQuantity);
    }
    within_product(product / denominator).ok_or(QuantityError::InvalidQuantity)
}

/// Share a unit count across one lot per weight, in proportion to the weights and exactly.
/// The rule is stated in `spec/quantity/README.md` and carried by the `allocate` rows of
/// `spec/quantity/vectors/examples.json`, which both twins run:
///
/// - the count is shared at its magnitude: every lot gets `|total| * weight / weightTotal`
///   truncated down, so no lot is rounded up past the share its own weight buys;
/// - the leftover units - always fewer than the number of lots - go one each to the lots with
///   the largest remainders, ranked remainder first, then the larger weight, then the earlier
///   lot: the ranking the money kit publishes at `crates/money/src/money.rs:370-374`;
/// - a zero total answers zero in every lot, and a weight of zero is a lot that gets nothing
///   and never borrows a unit;
/// - a negative total is shared as its magnitude and every lot comes back negative, so
///   `allocate(-total, weights)` is `allocate(total, weights)` negated lot for lot - the money
///   kit's own reading (`crates/money/src/money.rs:359` and `:381-384`), which is why a
///   reversal lands its rounding on the same lots the positive split does;
/// - a weight total larger than the count being shared is an answer, not a refusal: each lot
///   gets its own floor and the leftover is still ranked by remainder, so `allocate(2, &[10,
///   20])` is `[1, 1]`;
/// - an empty weight list, an all-zero weight list, a negative weight, a count outside
///   `-MAX_UNITS` through `MAX_UNITS` or a weight total above `MAX_UNITS` is
///   `INVALID_QUANTITY`.
///
/// The answer always sums to `total`, and no lot differs from the floor of its exact signed
/// share by more than one unit. The exact split into `parts` equal lots is one weight per lot:
/// `allocate(total, &[1; parts])`.
pub fn allocate(total: i64, weights: &[i64]) -> Result<Vec<i64>, QuantityError> {
    if weights.is_empty() {
        return Err(QuantityError::InvalidQuantity);
    }
    let total = i128::from(checked_count(total)?);
    let max = i128::from(MAX_UNITS);
    let mut weight_total: i128 = 0;
    for weight in weights {
        if *weight < 0 {
            return Err(QuantityError::InvalidQuantity);
        }
        weight_total += i128::from(checked_count(*weight)?);
        if weight_total > max {
            return Err(QuantityError::InvalidQuantity);
        }
    }
    if weight_total == 0 {
        return Err(QuantityError::InvalidQuantity);
    }
    // The whole is shared at its magnitude and the sign is restored on every lot, as the money
    // kit does, so `allocate` of a reversal is the reversal of `allocate`. `whole` is at most
    // `MAX_UNITS`, so every lot - and every lot plus one leftover unit - stays inside the range.
    let negative = total < 0;
    let whole = total.abs();
    let shares = weights
        .iter()
        .map(|weight| {
            let scaled = whole * i128::from(*weight);
            let share = scaled / weight_total;
            (share, scaled - share * weight_total)
        })
        .collect::<Vec<_>>();
    let leftover = usize::try_from(whole - shares.iter().map(|(share, _)| *share).sum::<i128>())
        .map_err(|_| QuantityError::InvalidQuantity)?;
    let mut order: Vec<usize> = (0..shares.len()).collect();
    order.sort_by(|a, b| {
        shares[*b]
            .1
            .cmp(&shares[*a].1)
            .then(weights[*b].cmp(&weights[*a]))
            .then(a.cmp(b))
    });
    let sign = if negative { -1 } else { 1 };
    let mut answer: Vec<i128> = shares.iter().map(|(share, _)| sign * *share).collect();
    for &index in &order[..leftover] {
        answer[index] += sign;
    }
    answer
        .into_iter()
        .map(|lot| i64::try_from(lot).map_err(|_| QuantityError::InvalidQuantity))
        .collect()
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
        apply_stock_change(balance, self.pair())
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

/// Compute a new balance for one eligible action, supplied as the pair
/// `[kind, units]`. The starting tuple is the first stage and the action pair is
/// the second, so an action that is malformed as well is answered with
/// `INVALID_BALANCE`, never with the action's own code. The caller verifies the
/// specific hold.
pub fn apply_stock_change(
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

/// Apply actions in order, returning only the final balance or the first error.
/// The starting tuple is validated before any action is decoded, and a pair is
/// decoded only when the plan reaches it, so the first failure in order is the
/// answer even when a later pair is malformed.
pub fn plan_stock_changes(
    balance: StockBalance,
    actions: &[(&str, i64)],
) -> Result<StockBalance, QuantityError> {
    available_units(balance)?;
    actions
        .iter()
        .copied()
        .try_fold(balance, apply_stock_change)
}
