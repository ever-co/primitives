// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use ever_money::{
    Decimal, Money, MoneyError, RoundingMode::HalfUp, STORAGE_SCALE, WORKING_SCALE,
    is_valid_decimal_string,
};
use serde::{Deserialize, Serialize};
use std::fmt;

const MAX_SPAN: i64 = 9_007_199_254_740_991;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecurringChange {
    pub currency: String,
    /// Fractional places for posting, from zero to six.
    pub decimals: u32,
    pub previous: String,
    pub next: String,
    /// Positive duration of the entire period, in milliseconds.
    pub period_ms: i64,
    /// End of the period minus the change instant, in milliseconds.
    pub remaining_ms: i64,
}

// Require named fields. A positional sequence could exchange the prices or durations.
impl<'de> Deserialize<'de> for RecurringChange {
    fn deserialize<D: serde::Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        struct NamedChange;

        impl<'de> serde::de::Visitor<'de> for NamedChange {
            type Value = RecurringChange;

            fn expecting(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
                out.write_str("an object containing recurring prices and durations")
            }

            fn visit_map<M: serde::de::MapAccess<'de>>(
                self,
                map: M,
            ) -> Result<Self::Value, M::Error> {
                #[derive(Deserialize)]
                #[serde(remote = "RecurringChange", rename_all = "camelCase")]
                struct Fields {
                    currency: String,
                    decimals: u32,
                    previous: String,
                    next: String,
                    period_ms: i64,
                    remaining_ms: i64,
                }
                Fields::deserialize(serde::de::value::MapAccessDeserializer::new(map))
            }
        }
        input.deserialize_map(NamedChange)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Proration {
    pub share: String,
    pub credit: String,
    pub charge: String,
    pub net: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProrationError {
    InvalidInput,
    Money(MoneyError),
}

impl ProrationError {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => "PRORATION_INVALID_INPUT",
            Self::Money(error) => error.code(),
        }
    }
}

impl fmt::Display for ProrationError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for ProrationError {}

impl From<MoneyError> for ProrationError {
    fn from(error: MoneyError) -> Self {
        Self::Money(error)
    }
}

fn amount(text: &str) -> bool {
    text.bytes()
        .all(|b| b.is_ascii_digit() || matches!(b, b'-' | b'.'))
        && is_valid_decimal_string(text)
}

fn storage(value: &Money) -> Result<String, MoneyError> {
    let units = value.amount().units_at(STORAGE_SCALE)?;
    Ok(Decimal::from_units(units, STORAGE_SCALE)?.to_string())
}

/// Round the two postings separately and return their signed difference.
pub fn prorate_change(input: &RecurringChange) -> Result<Proration, ProrationError> {
    if input.currency.len() != 3
        || !input.currency.bytes().all(|b| b.is_ascii_uppercase())
        || input.decimals > STORAGE_SCALE
        || !(1..=MAX_SPAN).contains(&input.period_ms)
        || !(-MAX_SPAN..=MAX_SPAN).contains(&input.remaining_ms)
        || !amount(&input.previous)
        || !amount(&input.next)
    {
        return Err(ProrationError::InvalidInput);
    }

    let remaining = input.remaining_ms.clamp(0, input.period_ms);
    let numerator = Decimal::from_units(remaining.into(), 0)?;
    let period = Decimal::from_units(input.period_ms.into(), 0)?;
    let share = Decimal::from_units(
        numerator.divide_units(&period, WORKING_SCALE)?,
        WORKING_SCALE,
    )?;
    let post = |price: &str| {
        Money::with_precision(price, &input.currency, input.decimals)?
            .multiply(&share, WORKING_SCALE, HalfUp)?
            .round(HalfUp)
    };
    let credit = post(&input.previous)?;
    let charge = post(&input.next)?;
    Ok(Proration {
        share: share.to_string(),
        credit: storage(&credit)?,
        charge: storage(&charge)?,
        net: storage(&charge.subtract(&credit)?)?,
    })
}
