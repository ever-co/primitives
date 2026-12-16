// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use super::*;

pub const RULE_MAX_GROUPS: usize = 20;
pub const RULE_MAX_RULES_PER_GROUP: usize = 50;

fn is_decimal_operand(value: &Value) -> bool {
    match value {
        Value::String(s) => ever_money::is_valid_decimal_string(s),
        Value::Number(n) => number_text(n).is_some_and(|s| !s.contains(['e', 'E'])),
        _ => false,
    }
}

/// Return stable codes in the order a rule editor should display them.
#[must_use]
pub fn validate_rule_definition(rule: &Value) -> Vec<&'static str> {
    let mut problems: Vec<&'static str> = Vec::new();
    let value_type = value_kind(rule);
    let operator = field(rule, "operator");

    let owner_type = field(rule, "ownerType");
    let owner_id = field(rule, "ownerId");

    if owner_type.is_empty() || owner_id.is_empty() {
        problems.push("RULE_OWNER_REQUIRED");
    } else {
        let scope = field(rule, "scope");
        if !scope.is_empty() && !is_scope_allowed_for_owner_type(owner_type, scope) {
            problems.push("RULE_SCOPE_NOT_ALLOWED");
        }
    }

    let attribute = field(rule, "attribute");
    if attribute.is_empty() {
        problems.push("RULE_DEFINITION_INCOMPLETE");
    }

    if operator.is_empty() {
        problems.push("RULE_DEFINITION_INCOMPLETE");
        return problems;
    }

    if !is_operator_allowed_for_type(operator, value_type) {
        problems.push("RULE_OPERATOR_NOT_ALLOWED_FOR_TYPE");
    }

    let scope = field(rule, "scope");
    if matches!(scope, "BUY" | "TARGET")
        && (attribute.starts_with("order.") || attribute.starts_with("commerce_cart."))
    {
        problems.push("RULE_ORDER_PATH_IN_CART_SCOPE");
    }
    let operand = &rule["value"];
    match operator {
        "IN" | "NOT_IN" => {
            if operand.as_array().is_none_or(Vec::is_empty) {
                problems.push("RULE_VALUE_NOT_ARRAY");
            }
        }
        "BETWEEN" => {
            let Some([low, high]) = operand.as_array().map(Vec::as_slice) else {
                problems.push("RULE_BETWEEN_INVALID");
                return problems;
            };
            let numeric = is_decimal_operand(low) && is_decimal_operand(high);
            if numeric
                && let (Some(a), Some(b)) = (decimal_value(low), decimal_value(high))
                && a.compare(&b).is_gt()
            {
                problems.push("RULE_BETWEEN_INVALID");
            }
            if matches!(value_type, "NUMBER" | "DECIMAL") && !numeric {
                problems.push("RULE_VALUE_TYPE_MISMATCH");
            }
        }
        "IS_NULL" => {
            if !operand.is_null() {
                problems.push("RULE_VALUE_NOT_ALLOWED");
            }
        }
        "MATCHES" => {
            if !operand
                .as_str()
                .is_some_and(|pattern| ever_regex_safety::is_safe_pattern(pattern, false))
            {
                problems.push("RULE_REGEX_UNSAFE");
            }
        }
        _ if value_type == "DECIMAL" && !operand.is_array() && !is_decimal_operand(operand) => {
            problems.push("RULE_VALUE_TYPE_MISMATCH")
        }
        _ => {}
    }
    problems
}

#[must_use]
pub fn validate_rule_set(rules: &[Value]) -> Vec<&'static str> {
    let mut problems = Vec::new();
    let mut groups = std::collections::BTreeMap::new();
    for rule in rules {
        problems.extend(validate_rule_definition(rule));
        *groups.entry(group_index(rule).to_bits()).or_insert(0usize) += 1;
    }
    if groups.len() > RULE_MAX_GROUPS {
        problems.push("RULE_SET_TOO_COMPLEX");
    }
    for size in groups.into_values() {
        if size > RULE_MAX_RULES_PER_GROUP {
            problems.push("RULE_SET_TOO_COMPLEX");
        }
    }
    problems
}
