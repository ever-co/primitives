// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::decimal::{pow10, trim};
use crate::{
    BigInt, Decimal, MAX_INTEGER_DIGITS, MoneyError, WORKING_SCALE, is_valid_decimal_string,
};
use num_bigint::Sign;
use std::cmp::Ordering;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RoundingMode {
    HalfUp,
    HalfEven,
    Up,
    Down,
    None,
}

#[must_use]
pub fn currency_decimals(currency: &str) -> u32 {
    match trim(currency).to_uppercase().as_str() {
        "BIF" | "CLP" | "DJF" | "GNF" | "ISK" | "JPY" | "KMF" | "KRW" | "PYG" | "RWF" | "UGX"
        | "UYI" | "VND" | "VUV" | "XAF" | "XOF" | "XPF" => 0,
        "BHD" | "IQD" | "JOD" | "KWD" | "LYD" | "OMR" | "TND" => 3,
        _ => 2,
    }
}

fn scale_ok(scale: u32) -> Result<(), MoneyError> {
    if scale > WORKING_SCALE {
        Err(MoneyError::InvalidScale)
    } else {
        Ok(())
    }
}

fn magnitude(n: &BigInt) -> BigInt {
    BigInt::from(n.magnitude().clone())
}

/// Whether a value carried as `units` at `scale` fits the amount contract of fourteen integer and
/// twelve fractional places. The comparison is on the value, so the ceiling reads the same at every
/// scale and measures a working value of an operation exactly as an amount is measured.
fn fits_amount_contract(units: &BigInt, scale: u32) -> bool {
    magnitude(units) < pow10(MAX_INTEGER_DIGITS as u32 + scale)
}

fn quotient(top: BigInt, bottom: BigInt, mode: RoundingMode) -> Result<BigInt, MoneyError> {
    if bottom.sign() == Sign::NoSign {
        return Err(MoneyError::DivisionByZero);
    }
    let negative = top.sign() != bottom.sign();
    let top = magnitude(&top);
    let bottom = magnitude(&bottom);
    let mut kept = &top / &bottom;
    let rest = top % &bottom;
    if rest.sign() != Sign::NoSign {
        let cmp = (&rest * 2u8).cmp(&bottom);
        let increment = match mode {
            RoundingMode::None => return Err(MoneyError::RoundingRequired),
            RoundingMode::Down => false,
            RoundingMode::Up => true,
            RoundingMode::HalfUp => cmp != Ordering::Less,
            RoundingMode::HalfEven => {
                cmp == Ordering::Greater
                    || (cmp == Ordering::Equal && &kept % 2u8 != BigInt::from(0))
            }
        };
        if increment {
            kept += 1;
        }
    }
    Ok(if negative { -kept } else { kept })
}

impl Decimal {
    /// Resolve the value at `scale`.
    ///
    /// The value handed to this method may be wider than a monetary amount — a product of two
    /// twelve-place amounts is twenty-four places, a division's quotient is wider still — because it
    /// is a working value, not an amount. What it answers is an amount, so the answer is what carries
    /// the contract.
    ///
    /// # Errors
    ///
    /// Returns `MoneyError::InvalidScale` when `scale` is beyond the representable range,
    /// `MoneyError::RoundingRequired` when `RoundingMode::None` meets a value that is not exact at
    /// `scale`, and `MoneyError::AmountOverflow` when the value it would answer needs more integer
    /// places than a monetary amount may hold.
    pub fn rounded(&self, scale: u32, mode: RoundingMode) -> Result<Self, MoneyError> {
        scale_ok(scale)?;
        let units = if self.scale <= scale {
            self.units_at(scale)?
        } else {
            quotient(self.units.clone(), pow10(self.scale - scale), mode)?
        };
        // A rounding that carries a value past the fourteenth integer place produced something no
        // monetary amount can hold. Name it here, where the rounding is known, instead of answering
        // with a value that fails later in `Money::minor_units` or in a column.
        if !fits_amount_contract(&units, scale) {
            return Err(MoneyError::AmountOverflow);
        }
        Self::from_units(units, scale)
    }
}

/// A currency amount and its chosen minor unit scale, independent of global state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Money {
    amount: Decimal,
    currency: String,
    decimals: u32,
}

impl Money {
    pub fn new(amount: &str, currency: &str) -> Result<Self, MoneyError> {
        Self::with_precision(amount, currency, currency_decimals(currency))
    }

    pub fn with_precision(amount: &str, currency: &str, decimals: u32) -> Result<Self, MoneyError> {
        let currency = trim(currency).to_uppercase();
        if currency.is_empty() {
            return Err(MoneyError::InvalidCurrency);
        }
        scale_ok(decimals)?;
        if !is_valid_decimal_string(amount) {
            return Err(MoneyError::InvalidDecimal);
        }
        Ok(Self {
            amount: amount.parse::<Decimal>()?.normalized(),
            currency,
            decimals,
        })
    }

    pub fn amount(&self) -> &Decimal {
        &self.amount
    }
    pub fn currency(&self) -> &str {
        &self.currency
    }
    pub fn decimals(&self) -> u32 {
        self.decimals
    }
    pub fn minor_units(&self) -> Result<BigInt, MoneyError> {
        self.amount.units_at(self.decimals)
    }

    fn replace(&self, amount: Decimal) -> Result<Self, MoneyError> {
        let amount = amount.normalized();

        // An operation leaves the amount contract even when both of its inputs fitted it: a
        // fourteen-place amount plus one, or a rounding carry, needs fifteen integer places. A Money
        // that holds one fails later in its own minor units or storage conversion, so refuse it here,
        // where the operation is known, instead of building the broken value.
        if !fits_amount_contract(amount.units(), amount.scale()) {
            return Err(MoneyError::AmountOverflow);
        }

        Ok(Self {
            amount,
            currency: self.currency.clone(),
            decimals: self.decimals,
        })
    }

    fn combine(
        &self,
        other: &Self,
        operation: fn(&Decimal, &Decimal) -> Decimal,
    ) -> Result<Self, MoneyError> {
        if self.currency != other.currency {
            return Err(MoneyError::CurrencyMismatch);
        }
        let mut result = self.replace(operation(&self.amount, &other.amount))?;
        result.decimals = self.decimals.max(other.decimals);
        Ok(result)
    }

    pub fn add(&self, other: &Self) -> Result<Self, MoneyError> {
        self.combine(other, Decimal::add)
    }
    pub fn subtract(&self, other: &Self) -> Result<Self, MoneyError> {
        self.combine(other, Decimal::subtract)
    }

    pub fn round(&self, mode: RoundingMode) -> Result<Self, MoneyError> {
        self.replace(self.amount.rounded(self.decimals, mode)?)
    }

    pub fn multiply(
        &self,
        factor: &Decimal,
        scale: u32,
        mode: RoundingMode,
    ) -> Result<Self, MoneyError> {
        scale_ok(scale)?;
        let product = self.amount.multiply(factor)?;
        // The product is a value this operation produced, so its width is measured before the mode is
        // consulted: rounding only drops fractional places, so a product with fifteen integer places
        // can never be rounded back inside the contract. Under `RoundingMode::None` the answer is
        // therefore the overflow, as it already is on the TypeScript twin.
        if !fits_amount_contract(product.units(), product.scale()) {
            return Err(MoneyError::AmountOverflow);
        }
        self.replace(product.rounded(scale, mode)?)
    }

    pub fn divide(
        &self,
        divisor: &Decimal,
        scale: u32,
        mode: RoundingMode,
    ) -> Result<Self, MoneyError> {
        scale_ok(scale)?;
        if divisor.units.sign() == Sign::NoSign {
            return Err(MoneyError::DivisionByZero);
        }
        let top = &self.amount.units * pow10(divisor.scale + scale);
        let bottom = &divisor.units * pow10(self.amount.scale);
        // Same rule as the product: the quotient this division is about to resolve is measured before
        // the mode, so `RoundingMode::None` reports the overflow rather than the inexactness.
        let truncated = &top / &bottom;
        if !fits_amount_contract(&truncated, scale) {
            return Err(MoneyError::AmountOverflow);
        }
        self.replace(Decimal::from_units(quotient(top, bottom, mode)?, scale)?)
    }

    /// Quantise the amount to a whole number of `increment` and report the correction.
    ///
    /// The step count is the exact integer division of the amount by the increment together with its
    /// remainder. Scaling the amount up to a fixed guard scale and dividing instead truncates the
    /// count to zero as soon as the increment is wider than that guard, so `0.01` at a
    /// `1000000000000` increment would vanish under every mode. Only the increment's distance from
    /// zero matters, so the decision is taken on magnitudes and the amount's sign is restored.
    ///
    /// # Errors
    ///
    /// Returns `MoneyError::ZeroIncrement` for an increment of zero, `MoneyError::InvalidScale` when
    /// the increment or the amount carries more places than the working scale,
    /// `MoneyError::InvalidDecimal` when the increment has more integer places than a monetary amount
    /// may hold, `MoneyError::RoundingRequired` when `RoundingMode::None` meets an amount that is not
    /// a whole number of increments, and `MoneyError::RoundingOverflow` when quantising would need
    /// more integer places than a monetary amount may hold.
    pub fn round_to_increment(
        &self,
        increment: &Decimal,
        mode: RoundingMode,
    ) -> Result<(Self, Self), MoneyError> {
        if increment.units.sign() == Sign::NoSign {
            return Err(MoneyError::ZeroIncrement);
        }

        // The widest of the currency, the increment and the amount itself: a narrower scale would
        // discard a wider increment, and pre-rounding the amount would invent a tie it never had.
        // Carrying the amount exactly is also what makes the difference the whole correction from
        // the input, so `amount + difference` is the quantised value for every input.
        let scale = self
            .decimals
            .max(increment.scale())
            .max(self.amount.scale());
        if scale > WORKING_SCALE {
            return Err(MoneyError::InvalidScale);
        }
        // An increment is a caller's input, so a refusal names its own defect: an increment with
        // fifteen integer places is not a monetary amount, whatever the amount would have done with
        // it. The TypeScript twin's rounding strategy refuses the same increment the same way.
        if !fits_amount_contract(increment.units(), increment.scale()) {
            return Err(MoneyError::InvalidDecimal);
        }
        let step = magnitude(&increment.units_at(scale)?);
        let amount_units = self.amount.units_at(scale)?;

        let negative = amount_units.sign() == Sign::Minus;
        let absolute = magnitude(&amount_units);
        let mut steps = &absolute / &step;
        let rest = &absolute % &step;

        if rest.sign() != Sign::NoSign {
            let cmp = (&rest * 2u8).cmp(&step);
            let bump = match mode {
                RoundingMode::None => return Err(MoneyError::RoundingRequired),
                RoundingMode::Down => false,
                RoundingMode::Up => true,
                RoundingMode::HalfUp => cmp != Ordering::Less,
                RoundingMode::HalfEven => {
                    cmp == Ordering::Greater
                        || (cmp == Ordering::Equal && &steps % 2u8 != BigInt::from(0))
                }
            };

            if bump {
                steps += 1;
            }
        }

        let rounded_units = if negative {
            -(&steps * &step)
        } else {
            &steps * &step
        };

        // Quantising away from zero can leave the amount contract even when both inputs fit it: a
        // fourteen-place amount at a wide step reaches fifteen integer places, which this crate
        // cannot hold. Name the refusal instead of failing inside the decimal constructor.
        if !fits_amount_contract(&rounded_units, scale) {
            return Err(MoneyError::RoundingOverflow);
        }

        let difference_units = &rounded_units - &amount_units;

        // A quantised value is a whole number of increments, so it is already exact at the wider of
        // the currency and the increment; only the correction needs the full quantising scale.
        let result_scale = self.decimals.max(increment.scale());

        Ok((
            Self {
                amount: Decimal::from_units(
                    &rounded_units / pow10(scale - result_scale),
                    result_scale,
                )?
                .normalized(),
                currency: self.currency.clone(),
                decimals: result_scale,
            },
            Self {
                amount: Decimal::from_units(difference_units, scale)?.normalized(),
                currency: self.currency.clone(),
                decimals: scale,
            },
        ))
    }

    /// Divide the rounded absolute total by weight, rank residuals, then restore the sign.
    pub fn allocate(&self, weights: &[Decimal]) -> Result<Vec<Self>, MoneyError> {
        let Some(scale) = weights.iter().map(Decimal::scale).max() else {
            return Ok(Vec::new());
        };
        // Every part is a share of this whole, so the whole is what bounds the width of the result,
        // and resolving it at the currency's scale is where a whole that no longer fits is refused.
        let whole = self
            .amount
            .rounded(self.decimals, RoundingMode::HalfUp)?
            .units;
        let mut scaled = weights
            .iter()
            .map(|w| w.units_at(scale))
            .collect::<Result<Vec<_>, _>>()?;
        if scaled.iter().any(|w| w.sign() == Sign::Minus) {
            return Err(MoneyError::NegativeWeight);
        }
        let mut total: BigInt = scaled.iter().sum();
        if total.sign() == Sign::NoSign {
            scaled.fill(BigInt::from(1));
            total = BigInt::from(scaled.len());
        }
        let absolute = magnitude(&whole);
        let mut remaining = absolute.clone();
        let mut parts = Vec::with_capacity(weights.len());
        let mut order = Vec::with_capacity(weights.len());
        for (index, weight) in scaled.iter().enumerate() {
            let numerator = &absolute * weight;
            let share = &numerator / &total;
            remaining -= &share;
            parts.push(share);
            order.push((index, numerator % &total, weight));
        }
        order.sort_by(|a, b| {
            b.1.cmp(&a.1)
                .then_with(|| b.2.cmp(a.2))
                .then_with(|| a.0.cmp(&b.0))
        });
        for (index, _, _) in order {
            if remaining.sign() == Sign::NoSign {
                break;
            }
            parts[index] += 1;
            remaining -= 1;
        }
        Ok(parts
            .into_iter()
            .map(|n| Self {
                amount: Decimal {
                    units: if whole.sign() == Sign::Minus { -n } else { n },
                    scale: self.decimals,
                },
                currency: self.currency.clone(),
                decimals: self.decimals,
            })
            .collect())
    }
}
