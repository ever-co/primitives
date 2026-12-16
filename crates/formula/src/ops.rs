// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::{
    Budget, Type, Val, calendar,
    number::{self, Rounding, as_integer, divide, fit, integer, product, units},
    value::{checked_text, length},
};
use ever_money::Decimal;
use std::cmp::Ordering;

type Answer = Result<Val, &'static str>;

fn compare(a: &Val, b: &Val, budget: &mut Budget) -> Result<Ordering, &'static str> {
    Ok(match (a, b) {
        (Val::Number(x), Val::Number(y)) | (Val::Duration(x), Val::Duration(y)) => x.compare(y),
        (Val::Date(x), Val::Date(y)) => x.cmp(y),
        (Val::Datetime(x), Val::Datetime(y)) => x.cmp(y),
        (Val::Boolean(x), Val::Boolean(y)) => x.cmp(y),
        (Val::Text(x), Val::Text(y)) => {
            budget.text(length(x) + length(y))?;
            x.encode_utf16().cmp(y.encode_utf16())
        }
        _ => return Err("TYPE_MISMATCH"),
    })
}

pub(crate) fn unary(op: &str, value: Val) -> Answer {
    Ok(match (op, value) {
        (_, Val::Null) => Val::Null,
        ("not", Val::Boolean(b)) => Val::Boolean(!b),
        ("-", Val::Number(n)) => Val::Number(units(-n.units(), n.scale())?),
        ("-", Val::Duration(n)) => Val::Duration(units(-n.units(), n.scale())?),
        _ => return Err("TYPE_MISMATCH"),
    })
}

fn shifted(ms: i64, seconds: &Decimal, subtract: bool) -> Answer {
    let millis = divide(
        &product(seconds, &integer(1000)?)?,
        &integer(1)?,
        0,
        Rounding::HalfAway,
    )?;
    let delta = i64::try_from(millis.units()).map_err(|_| "INVALID_DATE")?;
    let result = if subtract {
        ms.checked_sub(delta)
    } else {
        ms.checked_add(delta)
    };
    Ok(Val::Datetime(
        result
            .filter(|x| (calendar::FIRST..=calendar::LAST).contains(x))
            .ok_or("INVALID_DATE")?,
    ))
}

fn decimal(val: &Val) -> Result<&Decimal, &'static str> {
    match val {
        Val::Number(n) | Val::Duration(n) => Ok(n),
        _ => Err("TYPE_MISMATCH"),
    }
}
fn as_result(n: Decimal, ty: &Type) -> Answer {
    let n = fit(n)?;
    Ok(if *ty == Type::Duration {
        Val::Duration(n)
    } else {
        Val::Number(n)
    })
}

pub(crate) fn binary(op: &str, a: Val, b: Val, ty: &Type, budget: &mut Budget) -> Answer {
    if op == "&" {
        let mut text = a.as_text()?;
        text.push_str(&b.as_text()?);
        let size = length(&text);
        let result = checked_text(text)?;
        budget.text(size)?;
        return Ok(result);
    }
    if matches!(op, "and" | "or") {
        let deciding = Val::Boolean(op == "or");
        if a == deciding || b == deciding {
            return Ok(deciding);
        }
        if a == Val::Null || b == Val::Null {
            return Ok(Val::Null);
        }
        return Ok(Val::Boolean(op == "and"));
    }
    if a == Val::Null || b == Val::Null {
        return Ok(Val::Null);
    }
    if matches!(op, "=" | "!=" | "<" | "<=" | ">" | ">=") {
        let cmp = compare(&a, &b, budget)?;
        return Ok(Val::Boolean(match op {
            "=" => cmp.is_eq(),
            "!=" => cmp.is_ne(),
            "<" => cmp.is_lt(),
            "<=" => cmp.is_le(),
            ">" => cmp.is_gt(),
            _ => cmp.is_ge(),
        }));
    }
    match (op, &a, &b) {
        ("+" | "-", Val::Datetime(ms), Val::Duration(n)) => return shifted(*ms, n, op == "-"),
        ("+", Val::Duration(n), Val::Datetime(ms)) => return shifted(*ms, n, false),
        ("-", Val::Datetime(a), Val::Datetime(b)) => {
            return Ok(Val::Duration(units((a - b).into(), 3)?));
        }
        _ => {}
    }
    let (a, b) = (decimal(&a)?, decimal(&b)?);
    let result = match op {
        "+" => a.add(b),
        "-" => a.subtract(b),
        "*" => product(a, b)?,
        "/" => divide(a, b, 18, Rounding::HalfAway)?,
        _ => return Err("TYPE_MISMATCH"),
    };
    as_result(result, ty)
}

fn text_call(name: &str, args: &[Val], budget: &mut Budget) -> Answer {
    match (name, args) {
        ("len", [Val::Text(s)]) => {
            budget.text(length(s))?;
            Ok(Val::Number(integer(s.chars().count() as i64)?))
        }
        ("lower" | "upper" | "trim", [Val::Text(s)]) => {
            budget.text(length(s))?;
            let result = match name {
                "lower" => s.to_lowercase(),
                "upper" => s.to_uppercase(),
                _ => s
                    .trim_matches(|c: char| c == '\u{feff}' || (c.is_whitespace() && c != '\u{85}'))
                    .to_owned(),
            };
            let size = length(&result);
            let output = checked_text(result)?;
            budget.text(size)?;
            Ok(output)
        }
        ("left" | "right", [Val::Text(s), Val::Number(n)]) => {
            let count = usize::try_from(as_integer(n)?).map_err(|_| "INVALID_ARGUMENT")?;
            budget.text(length(s))?;
            let result = if name == "left" {
                s.chars().take(count).collect()
            } else {
                s.chars()
                    .skip(s.chars().count().saturating_sub(count))
                    .collect()
            };
            Ok(Val::Text(result))
        }
        ("starts_with" | "ends_with" | "contains", [Val::Text(s), Val::Text(part)]) => {
            budget.text(length(s) + length(part))?;
            Ok(Val::Boolean(match name {
                "starts_with" => s.starts_with(part),
                "ends_with" => s.ends_with(part),
                _ => s.contains(part),
            }))
        }
        _ => Err("TYPE_MISMATCH"),
    }
}

fn aggregate(name: &str, args: &[Val], ty: &Type, budget: &mut Budget) -> Answer {
    let items = match args {
        [Val::List(items)] => {
            budget.spend(items.len())?;
            items.as_slice()
        }
        _ => args,
    };
    let present = items.iter().filter(|v| !matches!(v, Val::Null));
    if matches!(name, "min" | "max") {
        let mut best: Option<&Val> = None;
        let wanted = if name == "min" {
            Ordering::Less
        } else {
            Ordering::Greater
        };
        for value in present {
            if let Some(b) = best
                && compare(value, b, budget)? != wanted
            {
                continue;
            }
            best = Some(value);
        }
        return Ok(best.cloned().unwrap_or(Val::Null));
    }
    if name == "count" {
        return Ok(Val::Number(integer(present.count() as i64)?));
    }
    let mut total = integer(0)?;
    let mut count = 0i64;
    for value in present {
        total = total.add(decimal(value)?);
        count += 1;
    }
    if name == "average" {
        if count == 0 {
            return Ok(Val::Null);
        }
        total = divide(&total, &integer(count)?, 18, Rounding::HalfAway)?;
    }
    as_result(total, ty)
}

pub(crate) fn call(
    name: &str,
    args: &[Val],
    ty: &Type,
    today: Option<i32>,
    budget: &mut Budget,
) -> Answer {
    if name == "is_blank" {
        return Ok(Val::Boolean(match args {
            [Val::Null] => true,
            [Val::Text(s)] => s.is_empty(),
            [Val::List(v)] => v.is_empty(),
            _ => false,
        }));
    }
    if args.contains(&Val::Null) {
        return Ok(Val::Null);
    }
    match (name, args) {
        ("abs", [v]) => {
            let d = decimal(v)?;
            as_result(units(d.units().magnitude().clone().into(), d.scale())?, ty)
        }
        ("round" | "round_down" | "round_up", [Val::Number(d), rest @ ..]) => {
            let step = match rest {
                [Val::Number(step)] => step.clone(),
                _ => integer(1)?,
            };
            let mode = match name {
                "round_up" => Rounding::Ceiling,
                "round_down" => Rounding::Floor,
                _ => Rounding::HalfAway,
            };
            Ok(Val::Number(number::round(d, &step, mode)?))
        }
        ("hours" | "minutes" | "to_hours" | "to_minutes", [v]) => {
            let unit = integer(if name.ends_with("hours") { 3600 } else { 60 })?;
            let d = decimal(v)?;
            let n = if name.starts_with("to_") {
                divide(d, &unit, 18, Rounding::HalfAway)?
            } else {
                product(d, &unit)?
            };
            as_result(n, ty)
        }
        ("contains", [Val::List(items), part]) => {
            budget.spend(items.len())?;
            for item in items {
                if !matches!(item, Val::Null) && compare(item, part, budget)?.is_eq() {
                    return Ok(Val::Boolean(true));
                }
            }
            Ok(Val::Boolean(false))
        }
        ("min" | "max" | "count" | "sum" | "average", _) => aggregate(name, args, ty, budget),
        (
            "len" | "lower" | "upper" | "trim" | "left" | "right" | "contains" | "starts_with"
            | "ends_with",
            _,
        ) => text_call(name, args, budget),
        _ => calendar::call(name, args, today),
    }
}
