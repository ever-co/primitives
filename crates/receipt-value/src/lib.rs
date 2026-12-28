// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use num_bigint::BigUint;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PartialReceipt {
    /// Posted value for the entire quantity, in major units.
    pub value: String,
    /// Number of fractional places in one posting, from 0 to 6.
    pub decimals: u8,
    pub quantity: String,
    /// Total quantity accepted before this receipt.
    pub received_before: String,
    /// Quantity accepted on this receipt alone.
    pub received: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReceiptValueError {
    InvalidInput,
    Exceeded,
}

impl ReceiptValueError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => "RECEIPT_VALUE_INVALID_INPUT",
            Self::Exceeded => "RECEIPT_VALUE_EXCEEDED",
        }
    }
}

impl fmt::Display for ReceiptValueError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for ReceiptValueError {}

// Each input and the sum of two quantities fit in u128. Their product can need 40 digits.
fn units(text: &str, scale: u8) -> Result<u128, ReceiptValueError> {
    use ReceiptValueError::InvalidInput;
    if text.is_empty() || text.len() > 21 {
        return Err(InvalidInput);
    }
    let (whole, fraction) = match text.split_once('.') {
        Some((_, "")) => return Err(InvalidInput),
        Some(parts) => parts,
        None => (text, ""),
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
        return Err(InvalidInput);
    }
    let mut value = whole.parse::<u128>().map_err(|_| InvalidInput)?;
    let mut digits = fraction.bytes();
    for _ in 0..scale {
        value = value * 10 + u128::from(digits.next().unwrap_or(b'0') - b'0');
    }
    if digits.any(|b| b != b'0') {
        return Err(InvalidInput);
    }
    Ok(value)
}

/// Return the increment between the two cumulative amounts, in major units.
pub fn receipt_value(input: &PartialReceipt) -> Result<String, ReceiptValueError> {
    use ReceiptValueError::{Exceeded, InvalidInput};
    if input.decimals > 6 {
        return Err(InvalidInput);
    }
    let value = units(&input.value, input.decimals)?;
    let quantity = units(&input.quantity, 6)?;
    let prior = units(&input.received_before, 6)?;
    let received = units(&input.received, 6)?;
    if quantity == 0 || received == 0 {
        return Err(InvalidInput);
    }
    if prior + received > quantity {
        return Err(Exceeded);
    }

    let through = |count: u128| (BigUint::from(value) * count + quantity / 2) / quantity;
    let share = through(prior + received) - through(prior);
    let places = usize::from(input.decimals);
    let mut digits = format!("{share:0width$}", width = places + 1);
    if places > 0 {
        digits.insert(digits.len() - places, '.');
    }
    Ok(digits)
}
