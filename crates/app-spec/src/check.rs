// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::form::{check_form, step};
use crate::issues::{AppIssue, AppIssueCode, compare_issues, issue};
use serde_json::Value;

const MOST_LEVELS: u32 = 12;

/// Find the blocks and lists that lie too deep. It never looks further down than that.
fn too_deep(value: &Value, path: &str, level: u32, found: &mut Vec<AppIssue>) {
    if !value.is_object() && !value.is_array() {
        return;
    }
    if level > MOST_LEVELS {
        let params = [
            ("what", "depth of nesting".into()),
            ("bound", "at most".into()),
            ("limit", MOST_LEVELS.into()),
            ("depth", level.into()),
        ];
        found.push(issue(AppIssueCode::OutOfRange, path, params));
        return;
    }
    match value {
        Value::Object(fields) => {
            for (key, child) in fields {
                too_deep(child, &step(path, key), level + 1, found);
            }
        }
        Value::Array(entries) => {
            for (at, child) in entries.iter().enumerate() {
                too_deep(child, &step(path, &at.to_string()), level + 1, found);
            }
        }
        _ => {}
    }
}

/// Check a document that a YAML or JSON parser has read. It runs nothing, reads nothing else and
/// changes nothing. The issues come sorted: errors first, then by place, then by code. A document that
/// is nested too deeply gets no other issues.
#[must_use]
pub fn check_document(document: &Value) -> Vec<AppIssue> {
    let mut issues = Vec::new();
    if let Some(spec) = document.get("spec") {
        too_deep(spec, "/spec", 1, &mut issues);
    }
    if issues.is_empty() {
        issues = check_form(document);
    }
    issues.sort_by(compare_issues);
    issues
}
