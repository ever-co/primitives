// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::Type;

pub(crate) fn signature(name: &str, args: &[Type]) -> Result<Type, (&'static str, Option<usize>)> {
    match name {
        "if" => {
            if args.len() != 3 {
                return Err(("ARGUMENT_COUNT", None));
            }
            if !matches!(args[0], Type::Boolean | Type::Null) {
                return Err(("TYPE_MISMATCH", Some(0)));
            }
            let then = &args[1];
            let otherwise = &args[2];
            match unify_types(then, otherwise) {
                Some(t) => Ok(t),
                None => Err(("TYPE_MISMATCH", Some(2))),
            }
        }
        "coalesce" => {
            if args.len() < 2 {
                return Err(("ARGUMENT_COUNT", None));
            }
            let mut shared = Type::Null;
            for (i, arg) in args.iter().enumerate() {
                match unify_types(&shared, arg) {
                    Some(t) => shared = t,
                    None => return Err(("TYPE_MISMATCH", Some(i))),
                }
            }
            Ok(shared)
        }
        "is_blank" => {
            if args.len() != 1 {
                return Err(("ARGUMENT_COUNT", None));
            }
            Ok(Type::Boolean)
        }
        "abs" => {
            if args.len() != 1 {
                return Err(("ARGUMENT_COUNT", None));
            }
            match &args[0] {
                Type::Number | Type::Duration | Type::Null => Ok(args[0].clone()),
                _ => Err(("TYPE_MISMATCH", Some(0))),
            }
        }
        "round" | "round_up" | "round_down" => {
            if args.is_empty() || args.len() > 2 {
                return Err(("ARGUMENT_COUNT", None));
            }
            for (i, arg) in args.iter().enumerate() {
                if !matches!(arg, Type::Number | Type::Null) {
                    return Err(("TYPE_MISMATCH", Some(i)));
                }
            }
            Ok(Type::Number)
        }
        "min" | "max" => {
            if args.is_empty() {
                return Err(("ARGUMENT_COUNT", None));
            }
            if args.len() == 1 {
                match &args[0] {
                    Type::Null => Ok(Type::Null),
                    Type::List(inner) => {
                        if is_ordered_kind(inner) {
                            Ok(*inner.clone())
                        } else {
                            Err(("TYPE_MISMATCH", Some(0)))
                        }
                    }
                    _ => Err(("TYPE_MISMATCH", Some(0))),
                }
            } else {
                let mut shared = Type::Null;
                for (i, arg) in args.iter().enumerate() {
                    match unify_types(&shared, arg) {
                        Some(t) => shared = t,
                        None => return Err(("TYPE_MISMATCH", Some(i))),
                    }
                }
                if !is_ordered_kind_or_null(&shared) {
                    return Err(("TYPE_MISMATCH", Some(0)));
                }
                Ok(shared)
            }
        }
        "len" => {
            if args.len() != 1 {
                return Err(("ARGUMENT_COUNT", None));
            }
            match &args[0] {
                Type::Text | Type::Null => Ok(Type::Number),
                _ => Err(("TYPE_MISMATCH", Some(0))),
            }
        }
        "lower" | "upper" | "trim" => {
            if args.len() != 1 {
                return Err(("ARGUMENT_COUNT", None));
            }
            match &args[0] {
                Type::Text | Type::Null => Ok(Type::Text),
                _ => Err(("TYPE_MISMATCH", Some(0))),
            }
        }
        "left" | "right" => {
            if args.len() != 2 {
                return Err(("ARGUMENT_COUNT", None));
            }
            if !matches!(args[0], Type::Text | Type::Null) {
                return Err(("TYPE_MISMATCH", Some(0)));
            }
            if !matches!(args[1], Type::Number | Type::Null) {
                return Err(("TYPE_MISMATCH", Some(1)));
            }
            Ok(Type::Text)
        }
        "contains" => {
            if args.len() != 2 {
                return Err(("ARGUMENT_COUNT", None));
            }
            let container = &args[0];
            let part = &args[1];
            match container {
                Type::List(inner) => {
                    if !is_scalar_kind_or_null(inner) {
                        return Err(("TYPE_MISMATCH", None));
                    }
                    if unify_types(inner, part).is_none() {
                        return Err(("TYPE_MISMATCH", Some(1)));
                    }
                    Ok(Type::Boolean)
                }
                Type::Text | Type::Null => {
                    if !matches!(part, Type::Text | Type::Null) {
                        return Err(("TYPE_MISMATCH", Some(1)));
                    }
                    Ok(Type::Boolean)
                }
                _ => Err(("TYPE_MISMATCH", Some(0))),
            }
        }
        "starts_with" | "ends_with" => {
            if args.len() != 2 {
                return Err(("ARGUMENT_COUNT", None));
            }
            if !matches!(args[0], Type::Text | Type::Null) {
                return Err(("TYPE_MISMATCH", Some(0)));
            }
            if !matches!(args[1], Type::Text | Type::Null) {
                return Err(("TYPE_MISMATCH", Some(1)));
            }
            Ok(Type::Boolean)
        }
        "today" => {
            if !args.is_empty() {
                return Err(("ARGUMENT_COUNT", None));
            }
            Ok(Type::Date)
        }
        "date" => {
            if args.len() != 3 {
                return Err(("ARGUMENT_COUNT", None));
            }
            for (i, arg) in args.iter().enumerate() {
                if !matches!(arg, Type::Number | Type::Null) {
                    return Err(("TYPE_MISMATCH", Some(i)));
                }
            }
            Ok(Type::Date)
        }
        "year" | "month" | "day" => {
            if args.len() != 1 {
                return Err(("ARGUMENT_COUNT", None));
            }
            match &args[0] {
                Type::Date | Type::Datetime | Type::Null => Ok(Type::Number),
                _ => Err(("TYPE_MISMATCH", Some(0))),
            }
        }
        "add_days" | "add_months" => {
            if args.len() != 2 {
                return Err(("ARGUMENT_COUNT", None));
            }
            if !matches!(args[0], Type::Date | Type::Null) {
                return Err(("TYPE_MISMATCH", Some(0)));
            }
            if !matches!(args[1], Type::Number | Type::Null) {
                return Err(("TYPE_MISMATCH", Some(1)));
            }
            Ok(Type::Date)
        }
        "days_between" | "months_between" | "years_between" => {
            if args.len() != 2 {
                return Err(("ARGUMENT_COUNT", None));
            }
            for (i, arg) in args.iter().enumerate() {
                if !matches!(arg, Type::Date | Type::Null) {
                    return Err(("TYPE_MISMATCH", Some(i)));
                }
            }
            Ok(Type::Number)
        }
        "hours" | "minutes" => {
            if args.len() != 1 {
                return Err(("ARGUMENT_COUNT", None));
            }
            match &args[0] {
                Type::Number | Type::Null => Ok(Type::Duration),
                _ => Err(("TYPE_MISMATCH", Some(0))),
            }
        }
        "to_hours" | "to_minutes" => {
            if args.len() != 1 {
                return Err(("ARGUMENT_COUNT", None));
            }
            match &args[0] {
                Type::Duration | Type::Null => Ok(Type::Number),
                _ => Err(("TYPE_MISMATCH", Some(0))),
            }
        }
        "sum" | "average" => {
            if args.len() != 1 {
                return Err(("ARGUMENT_COUNT", None));
            }
            match &args[0] {
                Type::Null => Ok(Type::Null),
                Type::List(inner) => {
                    if is_total_kind(inner) {
                        Ok(*inner.clone())
                    } else {
                        Err(("TYPE_MISMATCH", Some(0)))
                    }
                }
                _ => Err(("TYPE_MISMATCH", Some(0))),
            }
        }
        "count" => {
            if args.len() != 1 {
                return Err(("ARGUMENT_COUNT", None));
            }
            match &args[0] {
                Type::List(_) | Type::Null => Ok(Type::Number),
                _ => Err(("TYPE_MISMATCH", Some(0))),
            }
        }
        _ => Err(("UNKNOWN_FUNCTION", None)),
    }
}

fn is_ordered_kind(t: &Type) -> bool {
    matches!(
        t,
        Type::Number | Type::Text | Type::Date | Type::Datetime | Type::Duration
    )
}

fn is_ordered_kind_or_null(t: &Type) -> bool {
    matches!(
        t,
        Type::Number | Type::Text | Type::Date | Type::Datetime | Type::Duration | Type::Null
    )
}

fn is_total_kind(t: &Type) -> bool {
    matches!(t, Type::Number | Type::Duration)
}

fn is_scalar_kind_or_null(t: &Type) -> bool {
    matches!(
        t,
        Type::Number
            | Type::Text
            | Type::Boolean
            | Type::Date
            | Type::Datetime
            | Type::Duration
            | Type::Null
    )
}

fn unify_types(a: &Type, b: &Type) -> Option<Type> {
    if a == b {
        return Some(a.clone());
    }
    match (a, b) {
        (Type::Null, other) => Some(other.clone()),
        (other, Type::Null) => Some(other.clone()),
        _ => None,
    }
}

pub(crate) fn binary_type(
    operator: &str,
    left: &Type,
    right: &Type,
) -> Result<Type, Option<usize>> {
    match operator {
        "and" | "or" => {
            if !is_boolean_or_null(left) {
                return Err(Some(0));
            }
            if !is_boolean_or_null(right) {
                return Err(Some(1));
            }
            Ok(Type::Boolean)
        }
        "=" | "!=" | "<" | "<=" | ">" | ">=" => {
            let equality = operator == "=" || operator == "!=";
            let left_ok = is_comparable(left, equality);
            let right_ok = is_comparable(right, equality);

            if !left_ok || !right_ok {
                return Err(None);
            }
            let left_null = matches!(left, Type::Null);
            let right_null = matches!(right, Type::Null);
            let kinds_agree = left_null || right_null || left == right;

            if kinds_agree {
                Ok(Type::Boolean)
            } else {
                Err(None)
            }
        }
        "&" => {
            if !is_scalar_or_null(left) {
                return Err(Some(0));
            }
            if !is_scalar_or_null(right) {
                return Err(Some(1));
            }
            Ok(Type::Text)
        }
        "+" | "-" | "*" | "/" => {
            if let Some(result) = check_arithmetic_rule(operator, left, right) {
                return Ok(result);
            }

            let left_fits = is_arithmetic_kind(left);
            let right_fits = is_arithmetic_kind(right);
            let left_null = matches!(left, Type::Null);
            let right_null = matches!(right, Type::Null);

            if left_fits && right_fits && (left_null || right_null) {
                return Ok(Type::Null);
            }

            Err(None)
        }
        _ => Err(None),
    }
}

fn is_boolean_or_null(t: &Type) -> bool {
    matches!(t, Type::Boolean | Type::Null)
}

fn is_comparable(t: &Type, equality: bool) -> bool {
    if matches!(t, Type::Null) {
        return true;
    }
    if equality {
        is_scalar(t)
    } else {
        matches!(
            t,
            Type::Number | Type::Text | Type::Date | Type::Datetime | Type::Duration
        )
    }
}

fn is_scalar(t: &Type) -> bool {
    matches!(
        t,
        Type::Number | Type::Text | Type::Boolean | Type::Date | Type::Datetime | Type::Duration
    )
}

fn is_scalar_or_null(t: &Type) -> bool {
    is_scalar(t) || matches!(t, Type::Null)
}

fn is_arithmetic_kind(t: &Type) -> bool {
    matches!(
        t,
        Type::Number | Type::Duration | Type::Datetime | Type::Null
    )
}

fn check_arithmetic_rule(op: &str, left: &Type, right: &Type) -> Option<Type> {
    use Type::{Datetime, Duration, Number};
    match (op, left, right) {
        ("+" | "-" | "*" | "/", Number, Number) | ("/", Duration, Duration) => Some(Number),
        ("+" | "-", Duration, Duration)
        | ("-", Datetime, Datetime)
        | ("*" | "/", Duration, Number)
        | ("*", Number, Duration) => Some(Duration),
        ("+" | "-", Datetime, Duration) | ("+", Duration, Datetime) => Some(Datetime),
        _ => None,
    }
}
