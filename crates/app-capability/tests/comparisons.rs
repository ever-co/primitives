// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_app_capability::*;
use ever_app_spec::{AppIssue, AppIssueCode, issue_of};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;

type Failure = Box<dyn std::error::Error>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Vectors {
    reports: BTreeMap<String, Value>,
    rows: Vec<Row>,
    sentences: Vec<Sentence>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    note: String,
    document: Value,
    report: String,
    environment: Option<String>,
    #[serde(default)]
    settled: Vec<ResolvedNeed>,
    #[serde(default)]
    others: Vec<String>,
    result: Value,
}

#[derive(Deserialize)]
struct Sentence {
    issue: Value,
    text: String,
}

fn vectors() -> Result<Vectors, Failure> {
    let source = include_str!("../../../spec/app-capability/vectors/comparisons.json");
    Ok(serde_json::from_str(source)?)
}

impl Vectors {
    fn report(&self, name: &str) -> Result<CapabilityReport, Failure> {
        Ok(CapabilityReport::deserialize(&self.reports[name])?)
    }

    fn compare(&self, row: &Row) -> Result<Comparison, Failure> {
        let others = row.others.iter().map(|name| self.report(name));
        let others = others.collect::<Result<Vec<_>, _>>()?;
        let options = ComparisonOptions {
            environment: row.environment.as_deref(),
            settled: &row.settled,
            others: &others,
        };
        let report = self.report(&row.report)?;
        Ok(compare_with_target(&row.document, &report, options))
    }
}

#[test]
fn comparisons() -> Result<(), Failure> {
    let vectors = vectors()?;
    assert_eq!(vectors.rows.len(), 196);
    for row in &vectors.rows {
        let found = serde_json::to_value(vectors.compare(row)?)?;
        assert_eq!(found, row.result, "{}", row.note);
    }
    Ok(())
}

#[test]
fn sentences() -> Result<(), Failure> {
    let vectors = vectors()?;
    let mut issues: Vec<AppIssue> = Vec::new();
    for row in &vectors.rows {
        issues.extend(vectors.compare(row)?.issues);
    }
    assert_eq!(vectors.sentences.len(), 15);
    for Sentence { issue, text } in &vectors.sentences {
        let same = |found: &&AppIssue| {
            json!(found.code) == issue["code"] && json!(found.params) == issue["params"]
        };
        let found = issues
            .iter()
            .find(same)
            .ok_or("no example has this issue")?;
        assert_eq!(*text, found.to_string());
    }
    Ok(())
}

/// The report without the fields that are `null`.
fn without_null(value: &Value) -> Value {
    match value {
        Value::Object(fields) => {
            let fields = fields.iter().filter(|(_, value)| !value.is_null());
            fields
                .map(|(name, value)| (name.clone(), without_null(value)))
                .collect()
        }
        value => value.clone(),
    }
}

#[test]
fn reports() -> Result<(), Failure> {
    #[derive(Deserialize)]
    struct Reports {
        valid: Vec<Value>,
        invalid: Vec<Value>,
    }
    let source = include_str!("../../../spec/app-capability/vectors/reports.json");
    let Reports { valid, invalid } = serde_json::from_str(source)?;
    assert_eq!((valid.len(), invalid.len()), (7, 103));
    for value in valid.iter().chain(vectors()?.reports.values()) {
        let report = CapabilityReport::deserialize(value)?;
        // Fields that the crate does not know are kept.
        let written = serde_json::to_value(&report)?;
        assert_eq!(without_null(&written), without_null(value));
        assert_eq!(CapabilityReport::deserialize(&written)?, report);
    }
    for value in invalid {
        assert!(CapabilityReport::deserialize(&value).is_err(), "{value}");
    }
    Ok(())
}

#[test]
fn a_driver_writes_a_report() {
    let report = CapabilityReport {
        kind: "node".to_owned(),
        forms: Some(vec!["container".to_owned()]),
        plan: Some(OfferedPlan {
            schedules: Some(1.into()),
            ..OfferedPlan::default()
        }),
        ..CapabilityReport::default()
    };
    let written = json!({"kind": "node", "forms": ["container"], "plan": {"schedules": 1}});
    assert_eq!(json!(report), written);
    let document = json!({"spec": {"cron": [{"name": "a"}, {"name": "b"}]}});
    let found = compare_with_target(&document, &report, ComparisonOptions::default());
    let params = [
        ("limit", "schedules".into()),
        ("wanted", 2.into()),
        ("offered", 1.into()),
    ];
    let issue = issue_of(AppIssueCode::LimitAboveTarget, "/spec/cron", params);
    assert_eq!(found.issues, [issue]);
}
