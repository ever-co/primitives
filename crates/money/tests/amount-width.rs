// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

//! The amount contract bounds what an operation may return, not only what a caller may supply.
//!
//! `Money::new` has always refused a fifteen-integer-digit input. Until the width was checked at the
//! construction every operation returns through, `add`, `subtract`, `multiply`, `divide`, `round` and
//! `allocate` built such a value themselves: a `Money` holding fifteen integer places, which then
//! failed in its own `minor_units` or storage conversion, or was written straight into a
//! `numeric(20,6)` column.

use ever_money::{Decimal, Money, MoneyError, RoundingMode};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn exact(raw: &str, currency: &str, decimals: u32) -> Result<Money, Box<dyn std::error::Error>> {
    Ok(Money::with_precision(raw, currency, decimals)?)
}

#[test]
fn arithmetic_past_the_fourteen_integer_places_is_refused_by_name() -> TestResult {
    let ceiling = Money::new("99999999999999", "USD")?;

    assert_eq!(
        ceiling.add(&Money::new("1", "USD")?).err(),
        Some(MoneyError::AmountOverflow)
    );
    assert_eq!(
        ceiling.subtract(&Money::new("-1", "USD")?).err(),
        Some(MoneyError::AmountOverflow)
    );
    assert_eq!(
        ceiling
            .multiply(&"1000".parse::<Decimal>()?, 12, RoundingMode::HalfUp)
            .err(),
        Some(MoneyError::AmountOverflow)
    );
    assert_eq!(
        ceiling
            .divide(&"0.0001".parse::<Decimal>()?, 12, RoundingMode::HalfUp)
            .err(),
        Some(MoneyError::AmountOverflow)
    );
    assert_eq!(
        exact("99999999999999.5", "USD", 0)?
            .round(RoundingMode::Up)
            .err(),
        Some(MoneyError::AmountOverflow)
    );
    assert_eq!(
        exact("99999999999999.5", "USD", 0)?
            .allocate(&["1".parse::<Decimal>()?, "1".parse::<Decimal>()?])
            .err(),
        Some(MoneyError::AmountOverflow)
    );

    Ok(())
}

#[test]
fn the_same_operations_one_digit_below_the_ceiling_are_exact() -> TestResult {
    let below = Money::new("9999999999999", "USD")?;

    // The refusal is the documented ceiling, not a smaller limit a consumer routes around.
    assert_eq!(
        below.add(&Money::new("1", "USD")?).ok(),
        Money::new("10000000000000", "USD").ok()
    );
    assert_eq!(
        below
            .multiply(&"10".parse::<Decimal>()?, 12, RoundingMode::HalfUp)
            .ok(),
        Money::new("99999999999990", "USD").ok()
    );
    assert_eq!(
        exact("9999999999999.5", "USD", 0)?
            .round(RoundingMode::Up)
            .ok(),
        exact("10000000000000", "USD", 0).ok()
    );

    let parts = exact("9999999999999.5", "USD", 0)?
        .allocate(&["1".parse::<Decimal>()?, "1".parse::<Decimal>()?])?;
    let mut total = exact("0", "USD", 0)?;
    for part in &parts {
        total = total.add(part)?;
    }

    // The parts still sum back to the whole exactly.
    assert_eq!(total, exact("10000000000000", "USD", 0)?);

    Ok(())
}

#[test]
fn input_outside_the_contract_keeps_the_refusal_that_names_the_input() -> TestResult {
    assert_eq!(
        Money::new("100000000000000", "USD").err(),
        Some(MoneyError::InvalidDecimal)
    );
    assert_eq!(
        Money::new("1.0000000000001", "USD").err(),
        Some(MoneyError::InvalidDecimal)
    );

    Ok(())
}
