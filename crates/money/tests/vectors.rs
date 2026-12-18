// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_money::{BigInt, Decimal, Money, MoneyError, RoundingMode, is_valid_decimal_string};
use serde_json::{Value, json};
use std::cmp::Ordering;

type TestResult<T> = Result<T, Box<dyn std::error::Error>>;

fn scale(value: &Value) -> TestResult<u32> {
    Ok(u32::try_from(value.as_u64().ok_or("scale")?)?)
}
fn text(value: &Value) -> TestResult<&str> {
    Ok(value.as_str().ok_or("expected string")?)
}
fn decimal(value: &Value) -> TestResult<Decimal> {
    if let Some(raw) = value.as_str() {
        return Ok(raw.parse()?);
    }
    Ok(Decimal::from_units(
        text(&value["units"])?.parse()?,
        scale(&value["scale"])?,
    )?)
}
fn wire(d: Decimal) -> Value {
    json!({"units":d.units().to_string(),"scale":d.scale()})
}
fn evaluate(op: &str, args: &Value) -> TestResult<Value> {
    let a = &args[0];
    let b = &args[1];
    Ok(match op {
        "pow10" => json!(
            Decimal::from_units(BigInt::from(1), 0)?
                .units_at(scale(a)?)?
                .to_string()
        ),
        "isValidDecimalString" => json!(a.as_str().is_some_and(is_valid_decimal_string)),
        "assertDecimalString" => {
            let value = if let Some(n) = a.as_i64() {
                n.to_string()
            } else {
                text(a)?.to_owned()
            };
            assert!(is_valid_decimal_string(&value));
            json!(value.trim())
        }
        "parseDecimalString" => wire(decimal(a)?),
        "formatDecimalUnits" => {
            json!(Decimal::from_units(text(a)?.parse()?, scale(b)?)?.to_string())
        }
        "normalizeDecimalString" => json!(decimal(a)?.normalized().to_string()),
        "compareDecimalStrings" => json!(match decimal(a)?.compare(&decimal(b)?) {
            Ordering::Less => -1,
            Ordering::Equal => 0,
            Ordering::Greater => 1,
        }),
        "addDecimalStrings" => json!(decimal(a)?.add(&decimal(b)?).to_string()),
        "subtractDecimalStrings" => json!(decimal(a)?.subtract(&decimal(b)?).to_string()),
        "multiplyDecimalUnits" => wire(decimal(a)?.multiply(&decimal(b)?)?),
        "divideDecimalUnits" => json!(
            decimal(a)?
                .divide_units(&decimal(b)?, scale(&args[2])?)?
                .to_string()
        ),
        "toUnitsAtScale" => json!(decimal(a)?.units_at(scale(b)?)?.to_string()),
        _ => return Err(format!("unknown operation {op}").into()),
    })
}

#[test]
fn shared_decimal_vectors() -> TestResult<()> {
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("../../../spec/money/vectors/decimal.json"))?;
    assert!(!cases.is_empty());
    for c in cases {
        assert_eq!(
            evaluate(text(&c["op"])?, &c["args"])?,
            c["expected"],
            "{}",
            c["label"]
        );
    }
    Ok(())
}

#[test]
fn shared_money_vectors() -> TestResult<()> {
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("../../../spec/money/vectors/money.json"))?;
    assert!(!cases.is_empty());
    for c in cases {
        let amount = Money::new(text(&c["amount"])?, text(&c["currency"])?)?;
        let actual = match text(&c["op"])? {
            "round" => {
                let mode = match text(&c["mode"])? {
                    "HALF_EVEN" => RoundingMode::HalfEven,
                    "HALF_UP" => RoundingMode::HalfUp,
                    "DOWN" => RoundingMode::Down,
                    "UP" => RoundingMode::Up,
                    "NONE" => RoundingMode::None,
                    other => return Err(format!("mode {other}").into()),
                };
                json!(amount.round(mode)?.amount().to_string())
            }
            "allocate" => {
                let weights = c["weights"]
                    .as_array()
                    .ok_or("weights")?
                    .iter()
                    .map(decimal)
                    .collect::<TestResult<Vec<_>>>()?;
                json!(
                    amount
                        .allocate(&weights)?
                        .iter()
                        .map(|n| n.amount().to_string())
                        .collect::<Vec<_>>()
                )
            }
            "roundToIncrement" => {
                let mode = match text(&c["mode"])? {
                    "HALF_EVEN" => RoundingMode::HalfEven,
                    "HALF_UP" => RoundingMode::HalfUp,
                    "DOWN" => RoundingMode::Down,
                    "UP" => RoundingMode::Up,
                    "NONE" => RoundingMode::None,
                    other => return Err(format!("mode {other}").into()),
                };
                let result = amount.round_to_increment(&decimal(&c["increment"])?, mode);

                if let Some(error) = c.get("error") {
                    assert_eq!(result.err().map(MoneyError::code), Some(text(error)?));
                    continue;
                }

                let (rounded, difference) = result?;

                json!({
                    "rounded": rounded.amount().to_string(),
                    "difference": difference.amount().to_string(),
                })
            }
            "divide" => {
                let mode = match c["mode"].as_str().unwrap_or("HALF_UP") {
                    "NONE" => RoundingMode::None,
                    "UP" => RoundingMode::Up,
                    "HALF_EVEN" => RoundingMode::HalfEven,
                    "HALF_UP" => RoundingMode::HalfUp,
                    other => return Err(format!("mode {other}").into()),
                };
                let places = c.get("scale").map(scale).transpose()?.unwrap_or(12);
                let result = amount.divide(&decimal(&c["divisor"])?, places, mode);
                if let Some(error) = c.get("error") {
                    assert_eq!(result.err().map(MoneyError::code), Some(text(error)?));
                    continue;
                }
                json!(result?.amount().to_string())
            }
            _ => return Err("unknown money operation".into()),
        };
        assert_eq!(actual, c["expected"], "{}", c["label"]);
    }
    Ok(())
}

#[test]
fn wide_increments_keep_the_exact_step_count() -> TestResult<()> {
    let trillion: Decimal = "1000000000000".parse()?;
    let cases = [
        (
            "0.01",
            "1000000000000",
            RoundingMode::Up,
            "1000000000000",
            "999999999999.99",
        ),
        (
            "500000000000.01",
            "1000000000000",
            RoundingMode::HalfEven,
            "1000000000000",
            "499999999999.99",
        ),
        (
            "500000000000",
            "1000000000000",
            RoundingMode::HalfUp,
            "1000000000000",
            "500000000000",
        ),
        (
            "500000000000",
            "1000000000000",
            RoundingMode::HalfEven,
            "0",
            "-500000000000",
        ),
        (
            "500000000000",
            "1000000000000",
            RoundingMode::Down,
            "0",
            "-500000000000",
        ),
        (
            "-0.01",
            "1000000000000",
            RoundingMode::Up,
            "-1000000000000",
            "-999999999999.99",
        ),
        ("0.01", "1000000000000", RoundingMode::Down, "0", "-0.01"),
        (
            "1000000000000",
            "1000000000000",
            RoundingMode::None,
            "1000000000000",
            "0",
        ),
        ("-0.12", "0.05", RoundingMode::HalfUp, "-0.1", "0.02"),
        ("508.625", "0.05", RoundingMode::HalfUp, "508.65", "0.025"),
        ("1.4999", "1", RoundingMode::HalfUp, "1", "-0.4999"),
        ("1.5", "1", RoundingMode::HalfUp, "2", "0.5"),
        ("1.005", "1", RoundingMode::Down, "1", "-0.005"),
        ("2.5000001", "1", RoundingMode::HalfUp, "3", "0.4999999"),
    ];

    for (amount, increment, mode, rounded, difference) in cases {
        let money = Money::new(amount, "USD")?;
        let (quantised, correction) = money.round_to_increment(&increment.parse()?, mode)?;

        assert_eq!(quantised.amount().to_string(), rounded, "{amount} {mode:?}");
        assert_eq!(
            correction.amount().to_string(),
            difference,
            "{amount} {mode:?}"
        );
        assert_eq!(
            money
                .amount()
                .add(correction.amount())
                .normalized()
                .to_string(),
            quantised.amount().to_string(),
            "{amount} {mode:?}"
        );
    }

    // Quantising away from zero can leave the amount contract even when both inputs fit it.
    let ceiling = Money::new("99999999999999.999999999999", "USD")?;
    assert_eq!(
        ceiling.round_to_increment(&"0.05".parse()?, RoundingMode::HalfEven),
        Err(MoneyError::RoundingOverflow)
    );
    assert_eq!(
        ceiling.round_to_increment(&"1".parse()?, RoundingMode::Up),
        Err(MoneyError::RoundingOverflow)
    );
    let (stayed, change) = ceiling.round_to_increment(&"1".parse()?, RoundingMode::Down)?;
    assert_eq!(stayed.amount().to_string(), "99999999999999");
    assert_eq!(change.amount().to_string(), "-0.999999999999");
    assert_eq!(stayed.decimals(), 2);

    // An increment with more places than the working scale is refused before any step is counted.
    assert_eq!(
        Money::new("1.23", "USD")?
            .round_to_increment(&"0.0000000000001".parse()?, RoundingMode::HalfUp)
            .err()
            .map(MoneyError::code),
        Some("MONEY_INVALID_SCALE")
    );

    // The quantised value stays at the scale the currency and the step need, while the correction
    // keeps the scale where it is exact.
    let (paid, correction) =
        Money::new("100.5", "JPY")?.round_to_increment(&"1".parse()?, RoundingMode::HalfUp)?;
    assert_eq!(paid.amount().to_string(), "101");
    assert_eq!(paid.decimals(), 0);
    assert_eq!(paid.minor_units()?, BigInt::from(101));
    assert_eq!(correction.amount().to_string(), "0.5");
    assert_eq!(correction.decimals(), 1);
    assert_eq!(
        Money::new("0.01", "USD")?.round_to_increment(&trillion, RoundingMode::None),
        Err(MoneyError::RoundingRequired)
    );
    assert_eq!(
        Money::new("1", "USD")?.round_to_increment(&"0".parse()?, RoundingMode::HalfUp),
        Err(MoneyError::ZeroIncrement)
    );

    Ok(())
}

#[test]
fn invalid_inputs_return_portable_codes() -> TestResult<()> {
    for s in [
        "1e-7",
        ".5",
        "1.",
        "1.2.3",
        "１",
        "++1",
        "+1",
        "123456789012345",
        "1.0000000000001",
    ] {
        assert_eq!(Money::new(s, "USD"), Err(MoneyError::InvalidDecimal));
    }
    let one = Money::new("1", " usd ")?;
    assert_eq!(
        one.add(&Money::new("1", "EUR")?),
        Err(MoneyError::CurrencyMismatch)
    );
    assert_eq!(
        one.divide(&"0".parse()?, 12, RoundingMode::HalfUp),
        Err(MoneyError::DivisionByZero)
    );
    assert_eq!(
        one.divide(&"100000".parse()?, 0, RoundingMode::None),
        Err(MoneyError::RoundingRequired)
    );
    assert_eq!(
        one.allocate(&["-1".parse()?]),
        Err(MoneyError::NegativeWeight)
    );
    assert_eq!(
        Money::new("1.001", "USD")?.minor_units(),
        Err(MoneyError::ScaleLoss)
    );
    assert_eq!(
        ever_errors::DomainError::try_from(MoneyError::ScaleLoss)?.code(),
        "MONEY_SCALE_LOSS"
    );
    assert_eq!(
        one.multiply(&"0.015".parse()?, 2, RoundingMode::HalfEven)?
            .amount()
            .to_string(),
        "0.02"
    );
    assert_eq!(
        one.subtract(&Money::with_precision("0.001", "USD", 3)?)?
            .minor_units()?,
        BigInt::from(999)
    );
    Ok(())
}

#[test]
fn allocation_preserves_total_and_sign() -> TestResult<()> {
    for cents in -120_i32..=120 {
        let value = Decimal::from_units(BigInt::from(cents), 2)?;
        let amount = Money::new(&value.to_string(), "USD")?;
        for weights in [["1", "2.1", "3"], ["0", "0", "0"], ["20", "0", "0.1"]] {
            let parts = amount.allocate(
                &weights
                    .into_iter()
                    .map(str::parse)
                    .collect::<Result<Vec<Decimal>, _>>()?,
            )?;
            let units = parts
                .iter()
                .map(Money::minor_units)
                .collect::<Result<Vec<_>, _>>()?;
            assert_eq!(units.iter().sum::<BigInt>(), BigInt::from(cents));
            assert!(
                units.iter().all(|n| n.sign() == num_bigint::Sign::NoSign
                    || n.sign() == BigInt::from(cents).sign())
            );
        }
    }
    Ok(())
}
