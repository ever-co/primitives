// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

mod decimal;
mod money;

pub use decimal::{Decimal, is_valid_decimal_string};
pub use money::{Money, RoundingMode, currency_decimals};
pub use num_bigint::BigInt;

use ever_errors::{DomainError, ErrorDetails, InvalidError};
use std::fmt;

pub const WORKING_SCALE: u32 = 12;
pub const STORAGE_SCALE: u32 = 6;
pub const MAX_INTEGER_DIGITS: usize = 14;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoneyError {
    InvalidDecimal,
    InvalidCurrency,
    CurrencyMismatch,
    InvalidScale,
    ScaleLoss,
    DivisionByZero,
    RoundingRequired,
    NegativeWeight,
    ZeroIncrement,
    RoundingOverflow,
    AmountOverflow,
}

impl MoneyError {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidDecimal => "MONEY_NOT_DECIMAL_STRING",
            Self::InvalidCurrency => "MONEY_INVALID_CURRENCY",
            Self::CurrencyMismatch => "MONEY_CURRENCY_MISMATCH",
            Self::InvalidScale => "MONEY_INVALID_SCALE",
            Self::ScaleLoss => "MONEY_SCALE_LOSS",
            Self::DivisionByZero => "MONEY_DIVISION_BY_ZERO",
            Self::RoundingRequired => "ROUNDING_REQUIRED",
            Self::NegativeWeight => "MONEY_ALLOCATION_WEIGHT_NEGATIVE",
            Self::ZeroIncrement => "MONEY_ROUNDING_INCREMENT_ZERO",
            Self::RoundingOverflow => "MONEY_ROUNDING_OVERFLOW",
            Self::AmountOverflow => "MONEY_AMOUNT_OVERFLOW",
        }
    }
}

impl fmt::Display for MoneyError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for MoneyError {}

impl TryFrom<MoneyError> for DomainError {
    type Error = InvalidError;

    fn try_from(error: MoneyError) -> Result<Self, Self::Error> {
        Self::new(error.code(), error.to_string(), ErrorDetails::new())
    }
}
