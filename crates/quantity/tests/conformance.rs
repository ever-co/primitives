// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_quantity::StockChange::{Consume, Hold, Release};
use ever_quantity::{
    MAX_UNITS, QuantityError, StockBalance, StockChange, add, allocate, apply_stock_change,
    available_units, compare, divide_units, from_base_units, multiply_ratio, negate,
    plan_stock_changes, subtract, sum, to_base_units,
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

/// The pair as the fixture writes it. A kind that is not text, or a count an
/// `i64` cannot carry, is outside what this runtime can express and is reported
/// with the code the contract names for that defect.
fn action(tuple: &Value) -> Result<(&str, i64), QuantityError> {
    let kind = tuple[0].as_str().ok_or(QuantityError::InvalidAction)?;
    let units = tuple[1].as_i64().ok_or(QuantityError::InvalidQuantity)?;
    Ok((kind, units))
}

fn evaluate(row: &Value) -> Result<Value, QuantityError> {
    let before = balance(&row["before"])?;
    // The fixture hands the pair to the operation; the operation orders the
    // stages, starting tuple first and action pair second.
    let after = if let Some(steps) = row["actions"].as_array() {
        let actions: Vec<_> = steps.iter().map(action).collect::<Result<_, _>>()?;
        plan_stock_changes(before, &actions)?
    } else {
        apply_stock_change(before, action(&row["action"])?)?
    };
    Ok(json!([after.on_hand, after.held, after.protected]))
}

/// A balance with room for the largest action of its kind, so an `actions` row
/// measures the pair and never the capacity.
fn generous(kind: &str) -> StockBalance {
    StockBalance {
        on_hand: MAX_UNITS,
        held: if kind == "hold" { 0 } else { MAX_UNITS },
        protected: 0,
    }
}

#[test]
fn shared_examples() -> Result<(), Box<dyn std::error::Error>> {
    let examples: Value = serde_json::from_str(CASES)?;
    let decimal = examples["decimal"].as_array().ok_or("decimal rows")?;
    assert_eq!(decimal.len(), 60);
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
    let reverse = examples["reverse"].as_array().ok_or("reverse rows")?;
    assert_eq!(reverse.len(), 24);
    for row in reverse {
        let units = row[0].as_i64().ok_or("units")?;
        let places = i32::try_from(row[1].as_i64().ok_or("scale")?)?;
        match from_base_units(units, places) {
            Ok(text) => {
                assert_eq!(json!(text), row[2], "{row}");
                let reported = text.split('.').nth(1).map_or(0, |fraction| fraction.len());
                assert_eq!(
                    reported,
                    usize::try_from(places)?,
                    "{row} reports the requested scale"
                );
            }
            Err(error) => assert_eq!(json!(error.code()), row[2], "{row}"),
        }
    }

    let pairs = examples["actions"].as_array().ok_or("action rows")?;
    assert_eq!(pairs.len(), 18);
    for row in pairs {
        let kind = row[0].as_str().ok_or("kind")?;
        let units = row[1].as_i64().ok_or("units")?;
        let expected = row[2].as_str().ok_or("expected")?;
        let built = StockChange::new(kind, units);
        if expected == "ACCEPT" {
            let change =
                built.map_err(|error| format!("{kind} {units} refused with {}", error.code()))?;
            change
                .apply(generous(kind))
                .map_err(|error| format!("{kind} {units} applied with {}", error.code()))?;
            apply_stock_change(generous(kind), (kind, units))
                .map_err(|error| format!("{kind} {units} applied with {}", error.code()))?;
            continue;
        }
        assert_eq!(
            built.err().map(|error| error.code()),
            Some(expected),
            "{row}"
        );
        assert_eq!(
            apply_stock_change(generous(kind), (kind, units))
                .err()
                .map(|error| error.code()),
            Some(expected),
            "{row} refused by the operation as well"
        );
        if matches!(kind, "hold" | "release" | "consume") {
            let direct = match kind {
                "hold" => Hold(units),
                "release" => Release(units),
                _ => Consume(units),
            };
            assert_eq!(
                direct.apply(generous(kind)).err().map(|error| error.code()),
                Some(expected),
                "{row} refused when applied as well"
            );
        }
    }

    for (name, count) in [("stock", 44), ("plans", 23)] {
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
fn action_pairs_are_refused_where_they_are_decoded() -> Result<(), QuantityError> {
    for units in [0, -1, -MAX_UNITS, MAX_UNITS + 1, i64::MIN, i64::MAX] {
        assert_eq!(
            StockChange::new("hold", units),
            Err(QuantityError::InvalidQuantity),
            "hold {units}"
        );
        assert_eq!(
            StockChange::new("release", units),
            Err(QuantityError::InvalidQuantity),
            "release {units}"
        );
        assert_eq!(
            StockChange::new("consume", units),
            Err(QuantityError::InvalidQuantity),
            "consume {units}"
        );
    }
    for kind in ["sell", "Hold", "", "transfer", "hold "] {
        assert_eq!(StockChange::new(kind, 1), Err(QuantityError::InvalidAction));
        // Kind is checked first, so a bad kind is reported even with a bad count.
        assert_eq!(StockChange::new(kind, 0), Err(QuantityError::InvalidAction));
        assert_eq!(
            StockChange::new(kind, -1),
            Err(QuantityError::InvalidAction)
        );
    }
    for units in 1..=12 {
        assert_eq!(StockChange::new("hold", units)?, Hold(units));
        assert_eq!(StockChange::new("release", units)?, Release(units));
        assert_eq!(StockChange::new("consume", units)?, Consume(units));
    }
    assert_eq!(StockChange::new("hold", MAX_UNITS)?, Hold(MAX_UNITS));
    let roomy = StockBalance {
        on_hand: MAX_UNITS,
        held: 0,
        protected: 0,
    };
    let held = StockChange::new("hold", MAX_UNITS)?;
    let released = StockChange::new("release", MAX_UNITS - 1)?;
    let decoded = plan_stock_changes(roomy, &[("hold", MAX_UNITS), ("release", MAX_UNITS - 1)])?;
    assert_eq!(
        (decoded.on_hand, decoded.held, decoded.protected),
        (MAX_UNITS, 1, 0)
    );
    // The same two pairs, decoded first and applied one at a time, agree.
    assert_eq!(released.apply(held.apply(roomy)?)?, decoded);
    assert_eq!((held, released), (Hold(MAX_UNITS), Release(MAX_UNITS - 1)));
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
        // The starting tuple is the first stage, so it wins over the pair.
        assert_eq!(
            apply_stock_change(bad, ("hold", n)),
            Err(QuantityError::InvalidBalance)
        );
        assert_eq!(
            StockChange::Hold(n).apply(bad),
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
    let plan = [("hold", 1), ("hold", 1), ("consume", 7)];
    assert_eq!(
        plan_stock_changes(balance, &plan),
        Err(QuantityError::Unavailable)
    );
    assert_eq!(
        plan_stock_changes(balance, &[plan[2], plan[0]]),
        Err(QuantityError::HoldMissing)
    );
    // A malformed pair later in the plan never outranks the first real failure.
    assert_eq!(
        plan_stock_changes(balance, &[("consume", 7), ("hold", MAX_UNITS + 1)]),
        Err(QuantityError::HoldMissing)
    );
    assert_eq!(
        plan_stock_changes(balance, &[("hold", 2), ("sell", 1)]),
        Err(QuantityError::Unavailable)
    );
    assert_eq!(available_units(balance), Ok(1));
}

#[test]
fn conserve_stock_and_reverse_transfers() -> Result<(), QuantityError> {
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
                    for (kind, limit, error, delta_held, sold, inverse) in [
                        (
                            "hold",
                            free,
                            QuantityError::Unavailable,
                            n,
                            0,
                            Some(("release", n)),
                        ),
                        (
                            "release",
                            held,
                            QuantityError::HoldMissing,
                            -n,
                            0,
                            Some(("hold", n)),
                        ),
                        ("consume", held, QuantityError::HoldMissing, -n, n, None),
                    ] {
                        checked += 1;
                        let actual = apply_stock_change(before, (kind, n));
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

/// One row's answer from this twin, a refusal reported by its code.
fn answer(result: Result<Value, QuantityError>) -> Value {
    result.unwrap_or_else(|error| json!(error.code()))
}

fn scalar(row: &Value, key: &str) -> Result<i64, QuantityError> {
    row[key].as_i64().ok_or(QuantityError::InvalidQuantity)
}

fn list(row: &Value, key: &str) -> Result<Vec<i64>, QuantityError> {
    row[key]
        .as_array()
        .ok_or(QuantityError::InvalidQuantity)?
        .iter()
        .map(|value| value.as_i64().ok_or(QuantityError::InvalidQuantity))
        .collect()
}

#[test]
fn shared_arithmetic_examples() -> Result<(), Box<dyn std::error::Error>> {
    let examples: Value = serde_json::from_str(CASES)?;
    let family = |name: &str| -> Result<&Vec<Value>, Box<dyn std::error::Error>> {
        examples[name]
            .as_array()
            .ok_or_else(|| format!("the {name} family is missing").into())
    };

    for (name, want) in [
        ("add", 18usize),
        ("subtract", 19),
        ("sum", 18),
        ("compare", 16),
        ("multiplyRatio", 27),
        ("divideUnits", 20),
        ("allocate", 23),
        ("negate", 10),
    ] {
        assert_eq!(family(name)?.len(), want, "{name} row count");
    }

    for row in family("add")? {
        let actual =
            answer(add(scalar(row, "left")?, scalar(row, "right")?).map(|total| json!(total)));
        assert_eq!(actual, row["expected"], "{row}");
    }
    for row in family("subtract")? {
        let actual =
            answer(subtract(scalar(row, "from")?, &list(row, "take")?).map(|rest| json!(rest)));
        assert_eq!(actual, row["expected"], "{row}");
    }
    for row in family("sum")? {
        let actual = answer(sum(&list(row, "values")?).map(|total| json!(total)));
        assert_eq!(actual, row["expected"], "{row}");
    }
    for row in family("compare")? {
        let actual =
            answer(compare(scalar(row, "left")?, scalar(row, "right")?).map(|order| json!(order)));
        assert_eq!(actual, row["expected"], "{row}");
    }
    for row in family("negate")? {
        let actual = answer(negate(scalar(row, "value")?).map(|value| json!(value)));
        assert_eq!(actual, row["expected"], "{row}");
    }
    for row in family("multiplyRatio")? {
        let actual = answer(
            multiply_ratio(
                scalar(row, "value")?,
                scalar(row, "numerator")?,
                scalar(row, "denominator")?,
            )
            .map(|value| json!(value)),
        );
        assert_eq!(actual, row["expected"], "{row}");
    }
    for row in family("divideUnits")? {
        let actual = answer(
            divide_units(scalar(row, "total")?, scalar(row, "parts")?).map(|lots| json!(lots)),
        );
        assert_eq!(actual, row["expected"], "{row}");
    }
    for row in family("allocate")? {
        let actual =
            answer(allocate(scalar(row, "total")?, &list(row, "weights")?).map(|lots| json!(lots)));
        assert_eq!(actual, row["expected"], "{row}");
    }
    Ok(())
}

#[test]
fn arithmetic_is_exact_and_conserves_units() -> Result<(), QuantityError> {
    let mut checked = 0;
    for left in -9i64..=9 {
        for right in -9i64..=9 {
            let total = add(left, right)?;
            assert_eq!(total, left + right);
            assert_eq!(subtract(total, &[right])?, left);
            assert_eq!(sum(&[left, right])?, total);
            assert_eq!(compare(left, right)?, -compare(right, left)?);
            assert_eq!(negate(negate(left)?)?, left);
            assert_eq!(subtract(0, &[right])?, negate(right)?);
            checked += 6;
        }
    }
    for values in [
        &[][..],
        &[1][..],
        &[1, 2, 3],
        &[1, -1],
        &[5, 5, -5, -5],
        &[1, 2, 3, 4, 5],
    ] {
        let taken = values.iter().sum::<i64>();
        assert_eq!(sum(values)?, taken);
        assert_eq!(subtract(100, values)?, 100 - taken);
        checked += 2;
    }
    for value in [-MAX_UNITS, -1, 0, 1, MAX_UNITS] {
        assert_eq!(negate(negate(value)?)?, value);
        assert_eq!(add(value, negate(value)?)?, 0);
        assert_eq!(compare(value, value)?, 0);
        checked += 3;
    }
    assert_eq!(checked, 2193);
    Ok(())
}

#[test]
fn a_ratio_and_a_split_answer_in_exact_units() -> Result<(), QuantityError> {
    // A product wider than a count is measured on i128; only the quotient is published.
    assert_eq!(multiply_ratio(MAX_UNITS, MAX_UNITS, MAX_UNITS)?, MAX_UNITS);
    assert_eq!(multiply_ratio(MAX_UNITS, 2, 2)?, MAX_UNITS);
    assert_eq!(
        multiply_ratio(MAX_UNITS, MAX_UNITS, 1),
        Err(QuantityError::InvalidQuantity)
    );
    assert_eq!(
        multiply_ratio(MAX_UNITS, 1, 2),
        Err(QuantityError::InvalidQuantity)
    );
    assert_eq!(multiply_ratio(0, MAX_UNITS, 3)?, 0);

    let mut checked = 0;
    for value in -9i64..=9 {
        for parts in 1i64..=9 {
            let lots = divide_units(value, parts)?;
            assert_eq!(lots.len(), parts as usize, "{value} split {parts}");
            assert_eq!(lots.iter().sum::<i64>(), value, "{value} split {parts}");
            let spread = lots.iter().max().unwrap_or(&0) - lots.iter().min().unwrap_or(&0);
            assert_eq!(
                spread,
                if value % parts == 0 { 0 } else { 1 },
                "{value} split {parts}"
            );
            checked += 3;
        }
        for weights in [
            &[1i64][..],
            &[1, 1],
            &[1, 2, 3],
            &[3, 1],
            &[0, 1],
            &[5, 5, 1],
        ] {
            let weight_total = weights.iter().sum::<i64>();
            let lots = allocate(value, weights)?;
            assert_eq!(lots.len(), weights.len());
            assert_eq!(
                lots.iter().sum::<i64>(),
                value,
                "{value} shared {weights:?}"
            );
            for (lot, weight) in lots.iter().zip(weights) {
                if *weight == 0 {
                    assert_eq!(*lot, 0, "{value} shared {weights:?}");
                }
                // a lot never differs from the floor of its exact share by a whole unit
                let floor = (value * *weight).div_euclid(weight_total);
                assert!(
                    (0..=1).contains(&(lot - floor)),
                    "{value} shared {weights:?} lot {lot}"
                );
            }
            checked += 3;
        }
        assert_eq!(divide_units(value, 1)?, vec![value]);
        assert_eq!(allocate(value, &[1])?, vec![value]);
        assert_eq!(multiply_ratio(value, 2, 2)?, value);
        assert_eq!(multiply_ratio(value, 1, 1)?, value);
        checked += 3;
    }
    assert_eq!(checked, 19 * (27 + 18 + 3));
    Ok(())
}

#[test]
fn arithmetic_refuses_a_count_the_contract_cannot_hold() {
    for wide in [MAX_UNITS + 1, -(MAX_UNITS + 1), i64::MIN, i64::MAX] {
        assert_eq!(add(wide, 0), Err(QuantityError::InvalidQuantity), "{wide}");
        assert_eq!(add(0, wide), Err(QuantityError::InvalidQuantity), "{wide}");
        assert_eq!(
            subtract(wide, &[]),
            Err(QuantityError::InvalidQuantity),
            "{wide}"
        );
        assert_eq!(
            subtract(0, &[wide]),
            Err(QuantityError::InvalidQuantity),
            "{wide}"
        );
        assert_eq!(
            sum(&[0, wide]),
            Err(QuantityError::InvalidQuantity),
            "{wide}"
        );
        assert_eq!(
            compare(wide, 0),
            Err(QuantityError::InvalidQuantity),
            "{wide}"
        );
        assert_eq!(
            compare(0, wide),
            Err(QuantityError::InvalidQuantity),
            "{wide}"
        );
        assert_eq!(negate(wide), Err(QuantityError::InvalidQuantity), "{wide}");
        assert_eq!(
            multiply_ratio(wide, 1, 1),
            Err(QuantityError::InvalidQuantity),
            "{wide}"
        );
        assert_eq!(
            divide_units(wide, 1),
            Err(QuantityError::InvalidQuantity),
            "{wide}"
        );
        assert_eq!(
            allocate(wide, &[1]),
            Err(QuantityError::InvalidQuantity),
            "{wide}"
        );
    }
    assert_eq!(add(MAX_UNITS, 1), Err(QuantityError::InvalidQuantity));
    assert_eq!(add(MAX_UNITS, -1), Ok(MAX_UNITS - 1));
    assert_eq!(negate(MAX_UNITS), Ok(-MAX_UNITS));
    assert_eq!(sum(&[]), Ok(0));
    assert_eq!(subtract(MAX_UNITS, &[]), Ok(MAX_UNITS));
    // A fold that would cross the ceiling is refused at the step that crosses
    // it. A later value that would have brought it back does not rescue it.
    assert_eq!(
        sum(&[MAX_UNITS, 1, -1]),
        Err(QuantityError::InvalidQuantity)
    );
    assert_eq!(sum(&[MAX_UNITS, -1, 1]), Ok(MAX_UNITS));
    assert_eq!(
        subtract(0, &[1, MAX_UNITS]),
        Err(QuantityError::InvalidQuantity)
    );
    // A ratio that does not divide, and a divisor the operation cannot use.
    assert_eq!(multiply_ratio(1, 1, 2), Err(QuantityError::InvalidQuantity));
    assert_eq!(multiply_ratio(1, 1, 0), Err(QuantityError::InvalidQuantity));
    assert_eq!(
        multiply_ratio(1, 1, -1),
        Err(QuantityError::InvalidQuantity)
    );
    assert_eq!(
        multiply_ratio(MAX_UNITS, 2, 1),
        Err(QuantityError::InvalidQuantity)
    );
    assert_eq!(divide_units(5, 0), Err(QuantityError::InvalidQuantity));
    assert_eq!(
        divide_units(MAX_UNITS + 1, 1),
        Err(QuantityError::InvalidQuantity)
    );
    assert_eq!(allocate(5, &[]), Err(QuantityError::InvalidQuantity));
    assert_eq!(allocate(5, &[0, 0]), Err(QuantityError::InvalidQuantity));
    assert_eq!(allocate(5, &[-1]), Err(QuantityError::InvalidQuantity));
    assert_eq!(
        allocate(5, &[MAX_UNITS, MAX_UNITS]),
        Err(QuantityError::InvalidQuantity)
    );
}

#[test]
fn a_negative_arithmetic_result_reenters_the_stock_boundary_as_a_refusal()
-> Result<(), QuantityError> {
    let balance = StockBalance {
        on_hand: 10,
        held: 0,
        protected: 0,
    };
    let reversal = subtract(0, &[4])?;
    assert_eq!(reversal, -4);
    assert_eq!(
        apply_stock_change(balance, ("hold", reversal)),
        Err(QuantityError::InvalidQuantity)
    );
    let movement = add(3, 1)?;
    assert_eq!(
        apply_stock_change(balance, ("hold", movement)),
        Ok(StockBalance {
            on_hand: 10,
            held: 4,
            protected: 0,
        })
    );
    Ok(())
}
