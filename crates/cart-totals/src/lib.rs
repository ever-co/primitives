// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

mod model;
mod settlement;

use ever_money::{
    BigInt, Decimal, Money, MoneyError, RoundingMode::HalfUp, STORAGE_SCALE, WORKING_SCALE,
    is_valid_decimal_string,
};
use std::collections::BTreeMap;
use std::fmt;

pub use model::*;
pub use settlement::assert_cart_totals;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TotalsError {
    InvalidInput,
    NotSettled,
    Money(MoneyError),
}

impl TotalsError {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => "TOTALS_INVALID_INPUT",
            Self::NotSettled => "TOTALS_NOT_SETTLED",
            Self::Money(error) => error.code(),
        }
    }
}

impl fmt::Display for TotalsError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for TotalsError {}

impl From<MoneyError> for TotalsError {
    fn from(error: MoneyError) -> Self {
        Self::Money(error)
    }
}

fn precision(currency: &str, decimals: i32) -> Result<u32, TotalsError> {
    let places = u32::try_from(decimals).map_err(|_| TotalsError::InvalidInput)?;
    if places > STORAGE_SCALE
        || currency.len() != 3
        || !currency.bytes().all(|b| b.is_ascii_uppercase())
    {
        return Err(TotalsError::InvalidInput);
    }
    Ok(places)
}

fn amount(text: &str) -> Result<Decimal, TotalsError> {
    if !text
        .bytes()
        .all(|b| b.is_ascii_digit() || matches!(b, b'-' | b'.'))
        || !is_valid_decimal_string(text)
    {
        return Err(TotalsError::InvalidInput);
    }
    Ok(text.parse()?)
}

fn units(text: &str) -> Result<BigInt, TotalsError> {
    Ok(amount(text)?.units_at(WORKING_SCALE)?)
}

fn post(units: BigInt, decimals: u32) -> Result<String, TotalsError> {
    let rounded = Decimal::from_units(units, WORKING_SCALE)?.rounded(decimals, HalfUp)?;
    Ok(Decimal::from_units(rounded.units_at(STORAGE_SCALE)?, STORAGE_SCALE)?.to_string())
}

#[derive(Default)]
struct Charges<'a> {
    owners: BTreeMap<&'a str, bool>,
    subtotal: BigInt,
    discount: BigInt,
    tax: BigInt,
}

impl<'a> Charges<'a> {
    fn owner(&mut self, id: &'a str, inclusive: bool) -> Result<(), TotalsError> {
        if id.is_empty() || self.owners.insert(id, inclusive).is_some() {
            return Err(TotalsError::InvalidInput);
        }
        Ok(())
    }

    fn taxes(&mut self, rows: &[CartTaxLine]) -> Result<(), TotalsError> {
        for row in rows {
            if row.owner_id.is_empty() {
                return Err(TotalsError::InvalidInput);
            }
            let value = units(&row.amount)?;
            if self.owners.get(row.owner_id.as_str()) == Some(&true) {
                self.subtotal -= &value;
            }
            self.tax += value;
        }
        Ok(())
    }

    fn adjust(&mut self, rows: &[CartAdjustment], require_owner: bool) -> Result<(), TotalsError> {
        for row in rows {
            if row.owner_id.is_empty() {
                return Err(TotalsError::InvalidInput);
            }
            let value = units(&row.amount)?;
            let net = row.net_amount.as_deref().map(units).transpose()?;
            if require_owner && !self.owners.contains_key(row.owner_id.as_str()) {
                continue;
            }
            let effect = BigInt::from(net.as_ref().unwrap_or(&value).magnitude().clone());
            if value < BigInt::from(0) {
                self.discount += effect;
            } else if value > BigInt::from(0) {
                self.subtotal += effect;
            }
        }
        Ok(())
    }
}

fn balance(
    input: &CartTotalsInput,
    result: &mut CartTotals,
    grand: BigInt,
    decimals: u32,
) -> Result<(), TotalsError> {
    if input.transactions.is_none() && input.credit_lines.is_none() {
        return Ok(());
    }
    let mut credit = BigInt::from(0);
    let mut paid = BigInt::from(0);
    let mut refunded = BigInt::from(0);
    for value in input.credit_lines.iter().flatten() {
        credit += units(value)?;
    }
    for tx in input.transactions.iter().flatten() {
        let amount = units(&tx.amount)?;
        match tx.r#type.as_str() {
            "" => return Err(TotalsError::InvalidInput),
            "CAPTURE" | "CREDIT" | "MANUAL" if amount > BigInt::from(0) => paid += amount,
            "REFUND" | "CHARGEBACK" | "VOID" | "MANUAL" if amount < BigInt::from(0) => {
                refunded -= amount
            }
            _ => {}
        }
    }
    let due = grand - &credit - &paid + &refunded;
    result.credit_total = Some(post(credit, decimals)?);
    result.paid_total = Some(post(paid, decimals)?);
    result.refunded_total = Some(post(refunded, decimals)?);
    result.outstanding_total = Some(post(due, decimals)?);
    Ok(())
}

/// Calculate one document and require the rounded amounts to reconcile.
pub fn calculate_cart_totals(input: &CartTotalsInput) -> Result<CartTotals, TotalsError> {
    let decimals = precision(&input.currency, input.currency_decimals)?;
    let price = |value: &str| -> Result<Money, TotalsError> {
        amount(value)?;
        Ok(Money::with_precision(value, &input.currency, decimals)?)
    };
    let mut items = Charges::default();
    for line in &input.lines {
        items.owner(&line.id, line.is_tax_inclusive)?;
        let gross =
            price(&line.unit_price)?.multiply(&amount(&line.quantity)?, WORKING_SCALE, HalfUp)?;
        items.subtotal += gross.round(HalfUp)?.amount().units_at(WORKING_SCALE)?;
    }
    items.taxes(&input.line_tax_lines)?;
    items.adjust(&input.line_adjustments, true)?;
    items.adjust(
        input.document_adjustments.as_deref().unwrap_or_default(),
        false,
    )?;

    let mut shipping = Charges::default();
    for method in &input.shipping_methods {
        shipping.owner(&method.id, method.is_tax_inclusive)?;
        shipping.subtotal += price(&method.amount)?
            .round(HalfUp)?
            .amount()
            .units_at(WORKING_SCALE)?;
    }
    shipping.taxes(&input.shipping_tax_lines)?;
    shipping.adjust(&input.shipping_adjustments, false)?;

    let discount = &items.discount + &shipping.discount;
    let grand = &items.subtotal - &discount + &items.tax + &shipping.subtotal + &shipping.tax;
    let tax_total = post(items.tax, decimals)?;
    let mut result = CartTotals {
        currency: input.currency.clone(),
        currency_decimals: input.currency_decimals,
        item_subtotal: post(items.subtotal, decimals)?,
        item_discount_total: post(items.discount, decimals)?,
        item_tax_total: tax_total.clone(),
        shipping_subtotal: post(shipping.subtotal, decimals)?,
        shipping_discount_total: post(shipping.discount, decimals)?,
        shipping_tax_total: post(shipping.tax, decimals)?,
        discount_total: post(discount, decimals)?,
        tax_total,
        grand_total: post(grand.clone(), decimals)?,
        credit_total: None,
        paid_total: None,
        refunded_total: None,
        outstanding_total: None,
    };
    balance(input, &mut result, grand, decimals)?;
    assert_cart_totals(&result)?;
    Ok(result)
}
