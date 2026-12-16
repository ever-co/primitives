// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_quantity::{
    MAX_UNITS, QuantityError, StockBalance, StockChange, apply_stock_change, available_units,
    from_base_units, plan_stock_changes, to_base_units,
};
use serde_json::{Value, json};

const CASES: &str = include_str!("../../../spec/quantity/vectors/examples.json");

fn balance(tuple: &Value) -> Result<StockBalance, QuantityError> {
    let count = |n: usize| tuple[n].as_i64().ok_or(QuantityError::InvalidBalance);
    Ok(StockBalance {
        on_hand: count(0)?,
        held: count(1)?,
        protected: count(2)?,
    })
}

fn action(tuple: &Value) -> Result<StockChange, QuantityError> {
    let kind = tuple[0].as_str().ok_or(QuantityError::InvalidAction)?;
    let units = tuple[1].as_i64().ok_or(QuantityError::InvalidQuantity)?;
    StockChange::new(kind, units)
}

fn evaluate(row: &Value) -> Result<Value, QuantityError> {
    let before = balance(&row["before"])?;
    available_units(before)?;
    let after = if let Some(steps) = row["actions"].as_array() {
        let changes: Vec<_> = steps.iter().map(action).collect::<Result<_, _>>()?;
        plan_stock_changes(before, &changes)?
    } else {
        apply_stock_change(before, action(&row["action"])?)?
    };
    Ok(json!([after.on_hand, after.held, after.protected]))
}

#[test]
fn shared_examples() -> Result<(), Box<dyn std::error::Error>> {
    let examples: Value = serde_json::from_str(CASES)?;
    let decimal = examples["decimal"].as_array().ok_or("decimal rows")?;
    assert_eq!(decimal.len(), 42);
    for row in decimal {
        let input = row[0].as_str().ok_or("input")?;
        let scale = i32::try_from(row[1].as_i64().ok_or("scale")?)?;
        let actual = match to_base_units(input, scale) {
            Ok(units) => {
                let text = from_base_units(units, scale)?;
                let places = usize::try_from(scale)?;
                let (whole, fraction) = input.split_once('.').unwrap_or((input, ""));
                if places == 0 {
                    assert_eq!(text, whole);
                } else {
                    assert_eq!(text, format!("{whole}.{fraction:0<places$}"));
                }
                json!(units)
            }
            Err(error) => json!(error.code()),
        };
        assert_eq!(actual, row[2], "{row}");
    }
    for (name, count) in [("stock", 30), ("plans", 13)] {
        let rows = examples[name].as_array().ok_or("stock rows")?;
        assert_eq!(rows.len(), count);
        for row in rows {
            let actual = evaluate(row).unwrap_or_else(|e| json!(e.code()));
            assert_eq!(actual, row["expected"], "{row}");
        }
    }
    Ok(())
}

#[test]
fn round_trips_at_both_limits() -> Result<(), QuantityError> {
    for scale in 0..=12 {
        for n in 0..128 {
            for units in [n, MAX_UNITS - n] {
                assert_eq!(
                    to_base_units(&from_base_units(units, scale)?, scale)?,
                    units
                );
            }
        }
    }
    Ok(())
}

#[test]
fn out_of_range_inputs_are_checked_before_arithmetic() {
    for input in ["1。2", "7．5", "8,", &"7".repeat(100_000)] {
        assert_eq!(to_base_units(input, 6), Err(QuantityError::InvalidQuantity));
    }
    for scale in [i32::MIN, i32::MAX] {
        assert_eq!(to_base_units("9", scale), Err(QuantityError::InvalidScale));
        assert_eq!(from_base_units(-1, scale), Err(QuantityError::InvalidScale));
    }
    for n in [i64::MIN, i64::MAX, -1, MAX_UNITS + 1] {
        assert_eq!(from_base_units(n, 6), Err(QuantityError::InvalidQuantity));
        let bad = StockBalance {
            on_hand: 0,
            held: n,
            protected: n,
        };
        assert_eq!(
            apply_stock_change(bad, StockChange::Hold(n)),
            Err(QuantityError::InvalidBalance)
        );
    }
}

#[test]
fn first_failure_wins_even_after_a_successful_change() {
    let balance = StockBalance {
        on_hand: MAX_UNITS,
        held: 5,
        protected: MAX_UNITS - 6,
    };
    let plan = [
        StockChange::Hold(1),
        StockChange::Hold(1),
        StockChange::Consume(7),
    ];
    assert_eq!(
        plan_stock_changes(balance, &plan),
        Err(QuantityError::Unavailable)
    );
    assert_eq!(
        plan_stock_changes(balance, &[plan[2], plan[0]]),
        Err(QuantityError::HoldMissing)
    );
    assert_eq!(available_units(balance), Ok(1));
}

#[test]
fn conserve_stock_and_reverse_transfers() -> Result<(), QuantityError> {
    use StockChange::{Consume, Hold, Release};
    let mut checked = 0;
    for on_hand in 0..=10 {
        for held in 0..=on_hand {
            for protected in 0..=on_hand - held {
                let before = StockBalance {
                    on_hand,
                    held,
                    protected,
                };
                let free = on_hand - held - protected;
                assert_eq!(available_units(before)?, free);
                for n in 1..=11 {
                    for change in [Hold(n), Release(n), Consume(n)] {
                        checked += 1;
                        let actual = apply_stock_change(before, change);
                        let (limit, error, delta_held, sold, inverse) = match change {
                            Hold(_) => (free, QuantityError::Unavailable, n, 0, Some(Release(n))),
                            Release(_) => (held, QuantityError::HoldMissing, -n, 0, Some(Hold(n))),
                            Consume(_) => (held, QuantityError::HoldMissing, -n, n, None),
                        };
                        if n > limit {
                            assert_eq!(actual, Err(error));
                            continue;
                        }
                        let after = actual?;
                        assert_eq!(after.protected, protected);
                        assert_eq!(after.held, held + delta_held);
                        assert_eq!(after.on_hand, on_hand - sold);
                        assert_eq!(available_units(after)?, free - delta_held - sold);
                        if let Some(reverse) = inverse {
                            assert_eq!(apply_stock_change(after, reverse)?, before);
                        }
                    }
                }
            }
        }
    }
    assert_eq!(checked, 9438);
    Ok(())
}
