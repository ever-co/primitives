// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_rules::{PatternHost, Trace, evaluate_rule_set, resolve_attribute_path};
use serde_json::{Value, json};

fn form_date(mut value: Value) -> Value {
    let utc = |s: &mut String| {
        if s.as_bytes().get(10) == Some(&b'T')
            && s.get(11..).is_some_and(|clock| {
                clock.len() >= 5
                    && clock
                        .bytes()
                        .all(|c| c.is_ascii_digit() || matches!(c, b':' | b'.'))
            })
        {
            s.push('Z');
        }
    };
    match &mut value {
        Value::String(s) => utc(s),
        Value::Array(values) => {
            for v in values {
                if let Value::String(s) = v {
                    utc(s);
                }
            }
        }
        _ => {}
    }
    value
}

/// Form conditions interpret offset-free DATE timestamps as UTC.
/// Each row gets its own slot so text at the same path remains unchanged.
#[must_use]
pub fn evaluate_conditions(
    rows: &[Value],
    context: &Value,
    include_inactive: bool,
    host: &dyn PatternHost,
) -> Trace {
    let mut rules = Vec::new();
    let mut values = json!({});
    let mut names = Vec::new();
    for row in rows
        .iter()
        .filter(|v| !v.is_null() && (include_inactive || v["isActive"] != false))
    {
        let name = row["attribute"].as_str().unwrap_or_default();
        let slot = names.len().to_string();
        names.push(name);
        let date = row["valueType"] == "DATE";
        if let Some(raw) = resolve_attribute_path(context, name) {
            values[&slot] = if date {
                form_date(raw.into_owned())
            } else {
                raw.into_owned()
            };
        }
        let mut rule = json!({
            "attribute":slot,"id":row["id"].as_str().unwrap_or(name),
            "valueType":row["valueType"].as_str().unwrap_or("STRING"),
            "operator":row["operator"],"isNegated":row["isNegated"]==true,
            "priority":row["priority"],"groupIndex":row["groupIndex"],
        });
        if let Some(v) = row.get("value") {
            rule["value"] = if date {
                form_date(v.clone())
            } else {
                v.clone()
            };
        }
        rules.push(rule);
    }
    let mut result = evaluate_rule_set(&rules, &values, false, host);
    for key in result
        .unresolved_attributes
        .iter_mut()
        .chain(&mut result.coercion_failures)
    {
        if let Some(name) = key.parse::<usize>().ok().and_then(|i| names.get(i)) {
            *key = (*name).to_owned();
        }
    }
    result
}
