// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use ever_money::Decimal;
use ever_regex_safety::{sanitize_reg_exp, subject_within_limit};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{borrow::Cow, cmp::Ordering};

mod comparison;
mod date;
mod matrix;
mod validation;

use comparison::compare_values;
use date::date_instant;
pub use matrix::*;
pub use validation::*;

fn field<'a>(rule: &'a Value, name: &str) -> &'a str {
    rule.get(name).and_then(Value::as_str).unwrap_or_default()
}

fn value_kind(rule: &Value) -> &str {
    rule["valueType"].as_str().unwrap_or("STRING")
}

fn number_text(number: &serde_json::Number) -> Option<String> {
    let n = number.as_f64()?;
    n.is_finite()
        .then(|| ryu_js::Buffer::new().format_finite(n).to_owned())
}

fn decimal_value(value: &Value) -> Option<Decimal> {
    match value {
        Value::String(s) => s.parse().ok(),
        Value::Number(n) => number_text(n)?.parse().ok(),
        _ => None,
    }
}

fn group_index(rule: &Value) -> f64 {
    let n = rule["groupIndex"].as_f64().unwrap_or_default();
    if n == 0.0 { 0.0 } else { n }
}

/// Execute an approved, case-sensitive ECMAScript source under the host's limits.
/// Return None if the engine is unavailable or the comparison cannot be completed.
pub trait PatternHost {
    fn matches(&self, source: &str, subject: &str) -> Option<bool>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Decision {
    Matched,
    Mismatch,
    Unresolved,
    CoercionFailed,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Trace {
    pub matched: bool,
    pub matched_rules: Vec<String>,
    pub failed_rules: Vec<String>,
    pub unresolved_attributes: Vec<String>,
    pub coercion_failures: Vec<String>,
}

/// Resolve plain JSON keys and canonical array indices. Preserve a present null.
#[must_use]
pub fn resolve_attribute_path<'a>(context: &'a Value, path: &str) -> Option<Cow<'a, Value>> {
    let mut current = context;
    let mut parts = path.split('.').peekable();
    while let Some(segment) = parts.next() {
        if segment.is_empty() {
            return None;
        }
        current = match current {
            Value::Object(map) => map.get(segment)?,
            Value::Array(values) => {
                if segment == "length" && parts.peek().is_none() {
                    return Some(Cow::Owned(Value::from(values.len())));
                }
                let index = segment.parse::<usize>().ok()?;
                if index.to_string() != segment {
                    return None;
                }
                values.get(index)?
            }
            _ => return None,
        };
    }
    Some(Cow::Borrowed(current))
}

fn checked_match(host: &dyn PatternHost, attribute: &Value, operand: &Value) -> Option<bool> {
    let subject = attribute.as_str()?;
    if !subject_within_limit(subject) {
        return None;
    }
    let source = sanitize_reg_exp(operand.as_str()?, false).ok()?;
    host.matches(&source, subject)
}

/// Negation only changes the outcome of a successful comparison.
#[must_use]
pub fn decide(rule: &Value, context: &Value, host: &dyn PatternHost) -> Decision {
    let Some(value) = resolve_attribute_path(context, field(rule, "attribute")) else {
        return Decision::Unresolved;
    };
    let op = field(rule, "operator");
    let operand = &rule["value"];
    let result = if op == "MATCHES" {
        checked_match(host, &value, operand)
    } else {
        compare_values(op, &value, operand, value_kind(rule))
    };
    match result {
        None => Decision::CoercionFailed,
        Some(matched) if matched != (rule["isNegated"] == true) => Decision::Matched,
        Some(_) => Decision::Mismatch,
    }
}

#[must_use]
pub fn matches_rule(rule: &Value, context: &Value, host: &dyn PatternHost) -> bool {
    decide(rule, context, host) == Decision::Matched
}

fn priority(rule: &Value) -> f64 {
    rule["priority"].as_f64().unwrap_or_default()
}

/// Sort a private view. Evaluate every active row so a successful group never truncates the trace.
#[must_use]
pub fn evaluate_rule_set(
    rules: &[Value],
    context: &Value,
    include_inactive: bool,
    host: &dyn PatternHost,
) -> Trace {
    let mut active: Vec<_> = rules
        .iter()
        .filter(|row| !row.is_null() && (include_inactive || row["isActive"] != false))
        .collect();
    active.sort_by(|a, b| {
        group_index(a).total_cmp(&group_index(b)).then_with(|| {
            priority(a)
                .partial_cmp(&priority(b))
                .unwrap_or(Ordering::Equal)
        })
    });
    let mut trace = Trace {
        matched: active.is_empty(),
        ..Trace::default()
    };
    for group in active.chunk_by(|a, b| group_index(a) == group_index(b)) {
        let mut matched = true;
        for rule in group {
            let attr = field(rule, "attribute");
            let key = rule["id"].as_str().unwrap_or(attr).to_owned();
            let decision = decide(rule, context, host);
            if decision == Decision::Matched {
                trace.matched_rules.push(key);
            } else {
                matched = false;
                trace.failed_rules.push(key);
                match decision {
                    Decision::Unresolved => trace.unresolved_attributes.push(attr.to_owned()),
                    Decision::CoercionFailed => trace.coercion_failures.push(attr.to_owned()),
                    _ => {}
                }
            }
        }
        trace.matched |= matched;
    }
    trace
}

#[must_use]
pub fn rule_set_matches(
    rules: &[Value],
    context: &Value,
    include_inactive: bool,
    host: &dyn PatternHost,
) -> bool {
    evaluate_rule_set(rules, context, include_inactive, host).matched
}
