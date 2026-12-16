// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use super::*;

enum Comparable {
    Decimal(Decimal),
    Date(f64),
    Bool(bool),
    Text(String),
}

fn scalar_text(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => number_text(n),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn operand_text(value: &Value, kind: &str) -> Option<String> {
    match comparable(value, kind)? {
        Comparable::Decimal(d) => Some(d.normalized().to_string()),
        Comparable::Date(_) => scalar_text(value),
        Comparable::Bool(b) => Some(b.to_string()),
        Comparable::Text(s) => Some(s),
    }
}

fn js_trim(text: &str) -> &str {
    text.trim_matches(|c: char| c == '\u{feff}' || (c.is_whitespace() && c != '\u{85}'))
}

fn equals_comparable(left: &Comparable, right: &Comparable) -> bool {
    compare(left, right) == Some(Ordering::Equal)
}

fn comparable(value: &Value, kind: &str) -> Option<Comparable> {
    match kind {
        "NUMBER" | "DECIMAL" => decimal_value(value).map(Comparable::Decimal),
        "BOOLEAN" => {
            let b = match value {
                Value::Bool(b) => *b,
                Value::Number(n) => match n.as_f64()? {
                    1.0 => true,
                    0.0 => false,
                    _ => return None,
                },
                Value::String(s) => match s.as_str() {
                    "true" | "TRUE" | "1" => true,
                    "false" | "FALSE" | "0" => false,
                    _ => return None,
                },
                _ => return None,
            };
            Some(Comparable::Bool(b))
        }
        "DATE" => date_instant(value).map(Comparable::Date),
        _ => {
            let text = scalar_text(value)?;
            let trimmed = js_trim(&text);
            Some(Comparable::Text(if kind == "ENUM" {
                trimmed.to_uppercase()
            } else {
                trimmed.to_owned()
            }))
        }
    }
}

fn compare(a: &Comparable, b: &Comparable) -> Option<Ordering> {
    match (a, b) {
        (Comparable::Decimal(x), Comparable::Decimal(y)) => Some(x.compare(y)),
        (Comparable::Date(x), Comparable::Date(y)) => x.partial_cmp(y),
        (Comparable::Bool(x), Comparable::Bool(y)) => Some(x.cmp(y)),
        (Comparable::Text(x), Comparable::Text(y)) => Some(x.encode_utf16().cmp(y.encode_utf16())),
        _ => None,
    }
}

fn comparable_list(value: &Value, kind: &str) -> Option<Vec<Comparable>> {
    let mut result = Vec::new();
    match value {
        Value::Array(arr) => {
            for item in arr {
                if let Some(c) = comparable(item, kind) {
                    result.push(c);
                }
            }
        }
        _ => {
            if let Some(c) = comparable(value, kind) {
                result.push(c);
            }
        }
    }
    if result.is_empty() {
        None
    } else {
        Some(result)
    }
}

pub(super) fn compare_values(
    operator: &str,
    attribute: &Value,
    operand: &Value,
    kind: &str,
) -> Option<bool> {
    match operator {
        "IS_NULL" => Some(is_empty_value(attribute)),
        "EQ" | "NEQ" | "IN" | "NOT_IN" => evaluate_equality(operator, attribute, operand, kind),
        "GT" | "GTE" | "LT" | "LTE" => evaluate_ordering(operator, attribute, operand, kind),
        "BETWEEN" => evaluate_between(attribute, operand, kind),
        "CONTAINS" => evaluate_contains(attribute, operand, kind),
        "STARTS_WITH" | "ENDS_WITH" => evaluate_affix(operator, attribute, operand),
        _ => None,
    }
}

fn is_empty_value(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(s) => s.is_empty(),
        Value::Array(arr) => arr.is_empty(),
        _ => false,
    }
}

fn evaluate_equality(
    operator: &str,
    attribute: &Value,
    operand: &Value,
    kind: &str,
) -> Option<bool> {
    let operands = comparable_list(operand, kind)?;

    let candidates = comparable_list(attribute, kind)?;
    let matched = candidates.iter().any(|candidate| {
        operands
            .iter()
            .any(|entry| equals_comparable(candidate, entry))
    });

    Some(match operator {
        "NEQ" | "NOT_IN" => !matched,
        _ => matched,
    })
}

fn evaluate_ordering(
    operator: &str,
    attribute: &Value,
    operand: &Value,
    kind: &str,
) -> Option<bool> {
    let candidate = comparable(attribute, kind)?;

    if operand.is_array() {
        return None;
    }

    let entry = comparable(operand, kind)?;

    let comparison = compare(&candidate, &entry)?;

    Some(match operator {
        "GT" => comparison == Ordering::Greater,
        "GTE" => comparison != Ordering::Less,
        "LT" => comparison == Ordering::Less,
        _ => comparison != Ordering::Greater,
    })
}

fn evaluate_between(attribute: &Value, operand: &Value, kind: &str) -> Option<bool> {
    let arr = operand.as_array()?;
    if arr.len() != 2 {
        return None;
    }

    let candidate = comparable(attribute, kind)?;
    let low = comparable(&arr[0], kind)?;
    let high = comparable(&arr[1], kind)?;

    let above_low = compare(&candidate, &low)?;
    let below_high = compare(&candidate, &high)?;

    Some(above_low != Ordering::Less && below_high != Ordering::Greater)
}

fn evaluate_contains(attribute: &Value, operand: &Value, kind: &str) -> Option<bool> {
    if operand.is_array() {
        return None;
    }

    let entry = comparable(operand, kind)?;

    if let Value::String(s) = attribute {
        let entry_text = operand_text(operand, kind)?;
        return Some(s.contains(entry_text.as_str()));
    }

    if attribute.is_array() {
        let candidates = comparable_list(attribute, kind)?;
        return Some(
            candidates
                .iter()
                .any(|candidate| equals_comparable(candidate, &entry)),
        );
    }

    if let Value::Object(map) = attribute {
        let mut candidates: Vec<Comparable> = Vec::new();
        for value in map.values() {
            if let Some(c) = comparable(value, kind) {
                candidates.push(c);
            }
        }

        if candidates.is_empty() {
            return None;
        }

        return Some(
            candidates
                .iter()
                .any(|candidate| equals_comparable(candidate, &entry)),
        );
    }

    None
}

fn evaluate_affix(operator: &str, attribute: &Value, operand: &Value) -> Option<bool> {
    let attr_str = attribute.as_str()?;
    let op_str = operand.as_str()?;

    Some(match operator {
        "STARTS_WITH" => attr_str.starts_with(op_str),
        _ => attr_str.ends_with(op_str),
    })
}
