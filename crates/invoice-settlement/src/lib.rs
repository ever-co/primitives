// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

mod model;
pub use model::*;

use ever_money::{
    BigInt, Decimal, MAX_INTEGER_DIGITS, MoneyError, RoundingMode, WORKING_SCALE,
    is_valid_decimal_string,
};
use std::cmp::Ordering;
use std::fmt;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InvoiceError {
    InvalidInput,
    Overflow,
}

impl InvoiceError {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => "INVOICE_INVALID_INPUT",
            Self::Overflow => "MONEY_AMOUNT_OVERFLOW",
        }
    }
}

impl fmt::Display for InvoiceError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for InvoiceError {}

impl From<MoneyError> for InvoiceError {
    fn from(error: MoneyError) -> Self {
        match error {
            MoneyError::AmountOverflow => Self::Overflow,
            _ => Self::InvalidInput,
        }
    }
}

fn currency_code(code: &str) -> Result<(), InvoiceError> {
    if code.len() != 3 || !code.bytes().all(|c| c.is_ascii_uppercase()) {
        return Err(InvoiceError::InvalidInput);
    }
    Ok(())
}

fn terms(currency: &str, decimals: u32) -> Result<(), InvoiceError> {
    currency_code(currency)?;
    if decimals > WORKING_SCALE {
        return Err(InvoiceError::InvalidInput);
    }
    Ok(())
}

fn parse(text: &str) -> Result<Decimal, InvoiceError> {
    if !text.is_ascii() || text.trim() != text || !is_valid_decimal_string(text) {
        return Err(InvoiceError::InvalidInput);
    }
    Ok(text.parse()?)
}

fn units(posting: &InvoicePosting) -> Result<BigInt, InvoiceError> {
    currency_code(&posting.currency)?;
    Ok(parse(&posting.amount)?.units_at(WORKING_SCALE)?)
}

fn amount(value: BigInt) -> Result<String, InvoiceError> {
    let limit = BigInt::from(10).pow(MAX_INTEGER_DIGITS as u32 + WORKING_SCALE);
    if value.magnitude() >= limit.magnitude() {
        return Err(InvoiceError::Overflow);
    }
    Ok(Decimal::from_units(value, WORKING_SCALE)?
        .normalized()
        .to_string())
}

/// Validate the amount and currency of a positive, exact payment. The host checks authorization.
pub fn confirmed_invoice_amount(
    invoice: &InvoiceCurrency,
    payment: &InvoicePosting,
) -> Result<Option<String>, InvoiceError> {
    terms(&invoice.currency, invoice.currency_decimals)?;
    let value = units(payment)?;
    let step = BigInt::from(10).pow(WORKING_SCALE - invoice.currency_decimals);
    if payment.currency != invoice.currency
        || value <= BigInt::from(0)
        || &value % step != BigInt::from(0)
    {
        return Ok(None);
    }
    amount(value).map(Some)
}

/// Settle a complete ledger snapshot. Refunds have negative amounts.
pub fn settle_invoice(input: &InvoiceInput) -> Result<InvoiceBalance, InvoiceError> {
    terms(&input.currency, input.currency_decimals)?;
    let total = parse(&input.total)?;
    // Restrict the final sum, allowing wide intermediate values to cancel in any order.
    let mut net = BigInt::from(0);
    for posting in &input.payments {
        let value = units(posting)?;
        if posting.currency == input.currency {
            net += value;
        }
    }
    let rounded = total.rounded(input.currency_decimals, RoundingMode::HalfUp)?;
    let balance = rounded.units_at(WORKING_SCALE)? - &net;
    let (state, due, credit) = match balance.cmp(&BigInt::from(0)) {
        Ordering::Less => (InvoiceState::Overpaid, "0".into(), amount(-balance)?),
        Ordering::Equal => (InvoiceState::Settled, "0".into(), "0".into()),
        Ordering::Greater => (InvoiceState::Open, amount(balance)?, "0".into()),
    };
    Ok(InvoiceBalance {
        currency: input.currency.clone(),
        rounded_total: rounded.normalized().to_string(),
        net_paid: amount(net)?,
        amount_due: due,
        credit,
        state,
    })
}
