// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::block::Block;
use crate::form::{Finding, app_spec_version_of, check_form, step};
use crate::issues::{
    AppIssue, AppIssueCode, compare_issues, compare_steps, issue_of, newest_app_spec_version,
};
use crate::resolve::{AppPlace, issue_at_origin, resolve_spec};
use crate::rules::{AppFacts, check_rules};
use serde_json::Value;
use std::collections::BTreeSet;

const MOST_LEVELS: u32 = 12;
const MOST_HINTS: usize = 200;

/// Whether a block or a list in the value lies too deep.
fn is_too_deep(value: &Value, level: u32) -> bool {
    let inner = |child: &Value| is_too_deep(child, level + 1);
    match value {
        Value::Object(fields) => level > MOST_LEVELS || fields.values().any(inner),
        Value::Array(entries) => level > MOST_LEVELS || entries.iter().any(inner),
        _ => false,
    }
}

/// The first block or list that lies too deep, in the order of the paths.
fn first_too_deep(value: &Value, path: String, level: u32) -> Option<AppIssue> {
    if !is_too_deep(value, level) {
        return None;
    }
    if level > MOST_LEVELS {
        let params = [
            ("what", "depth of nesting".into()),
            ("bound", "at most".into()),
            ("limit", MOST_LEVELS.into()),
            ("depth", level.into()),
        ];
        return Some(issue_of(AppIssueCode::OutOfRange, &path, params));
    }
    let mut children: Vec<(String, &Value)> = match value {
        Value::Object(fields) => fields
            .iter()
            .map(|(key, child)| (step("", key), child))
            .collect(),
        Value::Array(entries) => (0..)
            .zip(entries)
            .map(|(at, child): (usize, _)| (step("", &at.to_string()), child))
            .collect(),
        _ => Vec::new(),
    };
    children.retain(|(_, child)| is_too_deep(child, level + 1));
    let first = children
        .into_iter()
        .min_by(|(left, _), (right, _)| compare_steps(&left[1..], &right[1..]));
    first.and_then(|(key, child)| first_too_deep(child, path + &key, level + 1))
}

/// Check the rules for one place, and name the places of the document itself.
fn check_place(source: &Value, version: u32, facts: AppFacts<'_>) -> Vec<AppIssue> {
    let (Some(block), Some(fields)) = (Block::of(source), source.as_object()) else {
        return Vec::new();
    };
    if version == 1 || facts.place == AppPlace::default() {
        return check_rules(block, block, version, facts);
    }
    let (spec, origins) = resolve_spec(fields, facts.place);
    let spec = Value::Object(spec);
    let found = Block::of(&spec).map(|spec| check_rules(spec, block, version, facts));
    let found = found.into_iter().flatten();
    // What is wrong in a change itself is found there and in its place.
    let mut seen = BTreeSet::new();
    found
        .map(|issue| issue_at_origin(issue, &origins))
        .filter(|issue| {
            let params = format!("{:?}", issue.params);
            seen.insert((issue.path.clone(), issue.code.as_str(), params))
        })
        .collect()
}

/// Check a document that a YAML or JSON parser has read. It runs nothing, reads nothing else and
/// changes nothing. The issues come sorted: errors first, then by place, then by code. A document that
/// is nested too deeply gets only one issue. Only the first 200 issues name a similar field.
///
/// Some rules need to know more than the document. Give what you know in `facts`. The changes for a
/// target or an environment can make a document wrong that is correct without them, so check it once for
/// each place where the app runs.
#[must_use]
pub fn check_document(document: &Value, facts: AppFacts<'_>) -> Vec<AppIssue> {
    let spec = document.get("spec");
    if let Some(deep) = spec.and_then(|spec| first_too_deep(spec, "/spec".to_owned(), 1)) {
        return vec![deep];
    }
    let (mut findings, checked) = check_form(document);
    if let Some(spec) = checked.get("spec") {
        let version = app_spec_version_of(document).unwrap_or_else(newest_app_spec_version);
        let broken = check_place(spec, version, facts);
        findings.extend(broken.into_iter().map(Finding::from));
    }
    findings.sort_by(|left, right| compare_issues(&left.issue, &right.issue));
    let finish = |(at, finding): (usize, Finding)| {
        if at < MOST_HINTS {
            finding.with_hint()
        } else {
            finding.issue
        }
    };
    findings.into_iter().enumerate().map(finish).collect()
}
