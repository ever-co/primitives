// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD
#![doc = include_str!("../README.md")]

mod balance;
pub use balance::{TaxShareBalance, TaxUnitShare, balance_tax_shares};

use ever_money::{Decimal, Money, MoneyError, RoundingMode::HalfUp, STORAGE_SCALE, WORKING_SCALE};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AmountType {
    Percent,
    Fixed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TaxBasis {
    Net,
    RunningTotal,
    PerUnit,
}

/// Missing flags mean a percentage on net. A fixed amount always applies per unit.
#[must_use]
pub const fn calculation_basis_of(
    amount_type: Option<AmountType>,
    is_compound: Option<bool>,
) -> TaxBasis {
    match (amount_type, is_compound) {
        (Some(AmountType::Fixed), _) => TaxBasis::PerUnit,
        (_, Some(true)) => TaxBasis::RunningTotal,
        _ => TaxBasis::Net,
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(
    tag = "amountType",
    rename_all = "SCREAMING_SNAKE_CASE",
    rename_all_fields = "camelCase"
)]
pub enum Charge {
    Percent {
        rate: String,
    },
    Fixed {
        fixed_amount: String,
        fixed_currency: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaxPart {
    #[serde(flatten)]
    pub charge: Charge,
    pub is_compound: bool,
    pub base_factor: String,
    pub factor_percent: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaxLineInput {
    pub currency: String,
    pub decimals: u32,
    pub net: String,
    pub quantity: String,
    pub parts: Vec<TaxPart>,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssessedPart {
    pub basis: TaxBasis,
    pub base_amount: String,
    pub amount: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaxAssessment {
    pub parts: Vec<AssessedPart>,
    pub tax_amount: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TaxError {
    InvalidInput,
    UnroundedNet,
    CurrencyMismatch,
    Money(MoneyError),
}

impl TaxError {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => "TAX_INVALID_INPUT",
            Self::UnroundedNet => "TAX_UNROUNDED_NET",
            Self::CurrencyMismatch => "TAX_CURRENCY_MISMATCH",
            Self::Money(error) => error.code(),
        }
    }
}

impl fmt::Display for TaxError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for TaxError {}

impl From<MoneyError> for TaxError {
    fn from(error: MoneyError) -> Self {
        Self::Money(error)
    }
}

fn decimal(text: &str) -> Result<Decimal, TaxError> {
    let magnitude = text.strip_prefix('-').unwrap_or(text);
    let mut pieces = magnitude.split('.');
    let digits =
        |s: &str, max| (1..=max).contains(&s.len()) && s.bytes().all(|n| n.is_ascii_digit());
    if !pieces.next().is_some_and(|s| digits(s, 14))
        || pieces.next().is_some_and(|s| !digits(s, 6))
        || pieces.next().is_some()
    {
        return Err(TaxError::InvalidInput);
    }
    Ok(text.parse()?)
}

fn currency(value: &str) -> Result<(), TaxError> {
    if value.len() != 3 || !value.bytes().all(|c| c.is_ascii_uppercase()) {
        return Err(TaxError::InvalidInput);
    }
    Ok(())
}

fn stored(amount: &Money) -> Result<String, TaxError> {
    let units = amount.amount().units_at(STORAGE_SCALE)?;
    Ok(Decimal::from_units(units, STORAGE_SCALE)?.to_string())
}

/// Round each posting before adding it to the base available to subsequent parts.
pub fn assess_tax_parts(input: &TaxLineInput) -> Result<TaxAssessment, TaxError> {
    currency(&input.currency)?;
    if input.decimals > STORAGE_SCALE {
        return Err(TaxError::InvalidInput);
    }
    let quantity = decimal(&input.quantity)?;
    let money = |text: &str| -> Result<Money, TaxError> {
        decimal(text)?;
        Ok(Money::with_precision(
            text,
            &input.currency,
            input.decimals,
        )?)
    };
    let net = money(&input.net)?;
    if net.round(HalfUp)? != net {
        return Err(TaxError::UnroundedNet);
    }

    let mut running = net.clone();
    let mut total = money("0")?;
    let mut parts = Vec::with_capacity(input.parts.len());
    for part in &input.parts {
        let start = if part.is_compound { &running } else { &net };
        let base = start
            .multiply(&decimal(&part.base_factor)?, WORKING_SCALE, HalfUp)?
            .round(HalfUp)?;
        let share = decimal(&part.factor_percent)?;
        let fraction = Decimal::from_units(share.units().clone(), share.scale() + 2)?;
        let (kind, charge) = match &part.charge {
            Charge::Percent { rate } => (
                AmountType::Percent,
                base.multiply(&decimal(rate)?, WORKING_SCALE, HalfUp)?,
            ),
            Charge::Fixed {
                fixed_amount,
                fixed_currency,
            } => {
                currency(fixed_currency)?;
                if fixed_currency != &input.currency {
                    return Err(TaxError::CurrencyMismatch);
                }
                (
                    AmountType::Fixed,
                    money(fixed_amount)?.multiply(&quantity, WORKING_SCALE, HalfUp)?,
                )
            }
        };
        let amount = charge
            .multiply(&fraction, WORKING_SCALE, HalfUp)?
            .round(HalfUp)?;
        parts.push(AssessedPart {
            basis: calculation_basis_of(Some(kind), Some(part.is_compound)),
            base_amount: stored(&base)?,
            amount: stored(&amount)?,
        });
        running = running.add(&amount)?;
        total = total.add(&amount)?;
    }
    Ok(TaxAssessment {
        parts,
        tax_amount: stored(&total)?,
    })
}
