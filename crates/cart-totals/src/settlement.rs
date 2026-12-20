// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use super::{CartTotals, TotalsError, amount, precision};
use ever_money::{BigInt, MoneyError};

/// Verify a stored snapshot independently of the source rows.
pub fn assert_cart_totals(snapshot: &CartTotals) -> Result<(), TotalsError> {
    let decimals = precision(&snapshot.currency, snapshot.currency_decimals)?;
    let value = |text: &str| {
        amount(text)?
            .units_at(decimals)
            .map_err(|error| match error {
                MoneyError::ScaleLoss => TotalsError::NotSettled,
                _ => TotalsError::Money(error),
            })
    };
    let magnitude = |text: &str| {
        let n = value(text)?;
        if n < BigInt::from(0) {
            return Err(TotalsError::NotSettled);
        }
        Ok(n)
    };
    let discount = magnitude(&snapshot.discount_total)?;
    if discount
        != magnitude(&snapshot.item_discount_total)? + magnitude(&snapshot.shipping_discount_total)?
    {
        return Err(TotalsError::NotSettled);
    }
    let tax = value(&snapshot.tax_total)?;
    if tax != value(&snapshot.item_tax_total)? {
        return Err(TotalsError::NotSettled);
    }
    let grand = value(&snapshot.grand_total)?;
    if grand
        != value(&snapshot.item_subtotal)? - discount
            + tax
            + value(&snapshot.shipping_subtotal)?
            + value(&snapshot.shipping_tax_total)?
    {
        return Err(TotalsError::NotSettled);
    }
    match (
        &snapshot.credit_total,
        &snapshot.paid_total,
        &snapshot.refunded_total,
        &snapshot.outstanding_total,
    ) {
        (None, None, None, None) => Ok(()),
        (Some(credit), Some(paid), Some(refunded), Some(due)) => {
            if grand - value(credit)? - magnitude(paid)? + magnitude(refunded)? == value(due)? {
                Ok(())
            } else {
                Err(TotalsError::NotSettled)
            }
        }
        _ => Err(TotalsError::NotSettled),
    }
}
