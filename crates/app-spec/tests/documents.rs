// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_app_spec::*;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::cmp::Ordering;
use std::collections::BTreeMap;

type Failure = Box<dyn std::error::Error>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Vectors {
    documents: BTreeMap<String, Value>,
    rows: Vec<Row>,
    settings: Vec<Setting>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Setting {
    setting: Value,
    secret: bool,
}

/// What a product would know, as lists.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, default, rename_all = "camelCase")]
struct Facts {
    repository_is_public: Option<bool>,
    licenses: BTreeMap<String, String>,
    secrets: Vec<String>,
    require_pinned_image: bool,
    /// The texts that each regular expression finds. One that is not here cannot be read.
    patterns: Option<BTreeMap<String, Vec<String>>>,
    /// The rights that have a description, by their kind.
    described: BTreeMap<String, Vec<String>>,
    #[serde(flatten)]
    place: Place,
}

#[derive(Default, Deserialize)]
struct Place {
    target: Option<String>,
    environment: Option<String>,
}

impl Place {
    fn read(&self) -> AppPlace<'_> {
        AppPlace {
            target: self.target.as_deref(),
            environment: self.environment.as_deref(),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    note: String,
    base: String,
    change: Vec<Vec<Value>>,
    #[serde(default)]
    facts: Facts,
    issues: Value,
}

/// Write a value at a JSON Pointer. Without a value the field is removed.
fn change(document: &mut Value, pointer: &str, value: Option<Value>) -> Result<(), Failure> {
    let Some((block, last)) = pointer.rsplit_once('/') else {
        *document = value.ok_or("no document")?;
        return Ok(());
    };
    let last = last.replace("~1", "/").replace("~0", "~");
    match (document.pointer_mut(block).ok_or("no such place")?, value) {
        (Value::Object(fields), Some(value)) => drop(fields.insert(last, value)),
        (Value::Object(fields), None) => drop(fields.remove(&last)),
        (Value::Array(entries), Some(value)) => entries[last.parse::<usize>()?] = value,
        _ => return Err(format!("{pointer} cannot be changed").into()),
    }
    Ok(())
}

fn vectors() -> Result<Vectors, Failure> {
    let source = include_str!("../../../spec/app-spec/vectors/documents.json");
    Ok(serde_json::from_str(source)?)
}

impl Row {
    fn document(&self, vectors: &Vectors) -> Result<Value, Failure> {
        let mut document = vectors.documents[&self.base].clone();
        for step in &self.change {
            let pointer = step[0].as_str().ok_or("no pointer")?;
            change(&mut document, pointer, step.get(1).cloned())?;
        }
        Ok(document)
    }

    fn check(&self, document: &Value) -> Vec<AppIssue> {
        let facts = &self.facts;
        let class = |spdx: &str| facts.licenses.get(spdx).cloned();
        let secret = |text: &str| facts.secrets.iter().any(|one| one == text);
        let matches = |pattern: &str, text: &str| {
            let texts = facts.patterns.as_ref()?.get(pattern)?;
            Some(texts.iter().any(|one| one == text))
        };
        let matches: &dyn Fn(&str, &str) -> Option<bool> = &matches;
        let described = |right: AppRight, name: &str| {
            let names = facts.described.get(match right {
                AppRight::Model => "model",
                AppRight::Connection => "connection",
                AppRight::Host => "host",
            });
            names.is_some_and(|names| names.iter().any(|one| one == name))
        };
        let facts = AppFacts {
            place: facts.place.read(),
            repository_is_public: facts.repository_is_public,
            license_class: Some(&class),
            looks_secret: Some(&secret),
            require_pinned_image: facts.require_pinned_image,
            matches_pattern: facts.patterns.as_ref().map(|_| matches),
            has_description: Some(&described),
        };
        check_document(document, facts)
    }
}

#[test]
fn documents() -> Result<(), Failure> {
    let vectors = vectors()?;
    assert_eq!(vectors.rows.len(), 431);
    for row in &vectors.rows {
        let mut document = row.document(&vectors)?;
        let issues = row.check(&document);
        assert_eq!(serde_json::to_value(&issues)?, row.issues, "{}", row.note);
        for issue in &issues {
            assert!(!issue.to_string().contains("hidden"), "{}", row.note);
            if let Some(fix) = &issue.fix {
                change(&mut document, &fix.path, Some(json!(fix.value)))?;
            }
        }
        let rest = row.check(&document);
        assert!(rest.iter().all(|issue| issue.fix.is_none()), "{}", row.note);
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Places {
    resolved: Vec<Resolved>,
    origins: AppOrigins,
    places: Vec<(String, String)>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Resolved {
    note: String,
    document: Value,
    place: Place,
    resolved: Value,
    origins: AppOrigins,
}

#[test]
fn places() -> Result<(), Failure> {
    let source = include_str!("../../../spec/app-spec/vectors/places.json");
    let vectors: Places = serde_json::from_str(source)?;
    assert_eq!(vectors.resolved.len(), 42);
    for row in vectors.resolved {
        let found = resolve_document(&row.document, row.place.read());
        assert_eq!(found.document, row.resolved, "{}", row.note);
        assert_eq!(found.origins, row.origins, "{}", row.note);
        for (to, from) in &found.origins {
            let mut value = found.document.pointer(to).cloned().ok_or("no such place")?;
            let mut source = row
                .document
                .pointer(from)
                .cloned()
                .ok_or("no such origin")?;
            if from.ends_with("/generate") {
                // A setting that is generated is a secret without the word.
                assert!(to.ends_with("/secret"), "{}", row.note);
                source = Value::Bool(true);
            }
            if found.origins.contains_key(&format!("{to}/secret")) {
                // This word comes from another place.
                for entry in [&mut value, &mut source] {
                    entry.as_object_mut().ok_or("no setting")?.remove("secret");
                }
            }
            // One unknown setting stands for settings that are no list.
            let is_same = value == source || value.is_null() && source == 1;
            assert!(is_same, "{}", row.note);
        }
    }
    assert_eq!(vectors.places.len(), 11);
    for (path, origin) in vectors.places {
        assert_eq!(origin_of(&vectors.origins, &path), origin, "{path}");
    }
    Ok(())
}

#[test]
fn sentences() -> Result<(), Failure> {
    let source = include_str!("../../../spec/app-spec/vectors/sentences.json");
    let sentences: Vec<Value> = serde_json::from_str(source)?;
    let vectors = vectors()?;
    let mut found = Vec::new();
    for row in &vectors.rows {
        found.extend(row.check(&row.document(&vectors)?));
    }
    assert_eq!(sentences.len(), 45);
    for sentence in &sentences {
        let wanted = &sentence["issue"];
        let same = |issue: &&AppIssue| {
            json!(issue.code) == wanted["code"] && json!(issue.params) == wanted["params"]
        };
        let issue = found.iter().find(same).ok_or("no example has this issue")?;
        assert_eq!(sentence["text"], issue.to_string());
    }
    Ok(())
}

#[test]
fn versions() {
    let version_of =
        |version: Value| app_spec_version_of(&json!({"spec": {"appSpecVersion": version}}));
    assert_eq!(
        [1, 2, 3, 1000].map(|v| version_of(json!(v))),
        [1, 2, 3, 1000].map(Some)
    );
    let wrong = [
        json!(0),
        json!(-1),
        json!(1.5),
        json!(1001),
        json!("2"),
        Value::Null,
    ];
    assert_eq!(wrong.map(version_of), [None; 6]);
    let none = [
        Value::Null,
        json!({}),
        json!({"spec": 1}),
        json!({"spec": {}}),
    ];
    assert_eq!(
        none.map(|document| app_spec_version_of(&document)),
        [Some(1); 4]
    );
    assert_eq!(newest_app_spec_version(), 2);
}

#[test]
fn one_order() -> Result<(), Failure> {
    use AppIssueCode::{InvalidEnum as B, InvalidType as C, Required as D};
    use AppIssueLevel::{Error, Info, Warning};
    let issue = |(level, path, code): &(AppIssueLevel, &str, AppIssueCode)| AppIssue {
        code: *code,
        rule: None,
        level: *level,
        path: (*path).to_owned(),
        params: BTreeMap::new(),
        fix: None,
    };
    let sorted = [
        (Error, "", D),
        (Error, "/a", B),
        (Error, "/a", C),
        (Error, "/a/2", B),
        (Error, "/a/10", B),
        (Error, "/a/10/b", B),
        (Error, "/a/!", B),
        (Error, "/a/1a", B),
        (Error, "/a/\u{ffee}", B),
        (Error, "/a/\u{1f600}", B),
        (Error, "/a!", B),
        (Error, "/spec", B),
        (Error, "/spec/", B),
        (Error, "/spec//x", B),
        (Error, "/spec/1", B),
        (Error, "/spec/1/", B),
        (Error, "/spec/1/0", B),
        (Error, "/spec/9", B),
        (Error, "/spec/01", B),
        (Error, "/spec/10", B),
        (Error, "/spec/1a", B),
        (Error, "/spec/a", B),
        (Warning, "/a", B),
        (Info, "/", B),
    ];
    for (at, left) in sorted.iter().enumerate() {
        for (other, right) in sorted.iter().enumerate() {
            let order = compare_issues(&issue(left), &issue(right));
            assert_eq!(order, at.cmp(&other), "{left:?} {right:?}");
        }
    }
    assert_eq!(
        compare_issues(&issue(&sorted[0]), &issue(&sorted[0])),
        Ordering::Equal
    );
    Ok(())
}

#[test]
fn secret_settings() -> Result<(), Failure> {
    let settings = vectors()?.settings;
    assert_eq!(settings.len(), 13);
    for Setting { setting, secret } in settings {
        assert_eq!(is_secret_setting(&setting), secret, "{setting}");
    }
    Ok(())
}

#[test]
fn without_facts_their_rules_are_silent() {
    let document = json!({"kind": "app", "spec": {
        "license": {"spdx": "MIT", "class": "green"},
        "env": [{"name": "A", "prompt": {"description": "Any.", "example": "hunter2"}}],
    }});
    assert!(check_document(&document, AppFacts::default()).is_empty());
}

#[test]
fn environments() {
    let environments = json!({
        "test": {"cron": []}, "x-prod": {"env": []}, "x-": 1, "preview": {}, "broken": [],
    });
    let document = json!({"spec": {"environments": environments}});
    let found = environments_of(&document);
    let names: Vec<&str> = found.iter().map(|&(name, _)| name).collect();
    assert_eq!(names, ["preview", "test"]);
    assert_eq!(json!(found[1].1), environments["test"]);
    for document in [
        Value::Null,
        json!({}),
        json!({"spec": 1}),
        json!({"spec": {"environments": [{}]}}),
    ] {
        assert!(environments_of(&document).is_empty());
    }
}

#[test]
fn codes_have_one_spelling() -> Result<(), Failure> {
    let source = include_str!("../../../spec/app-spec/rules.json");
    assert_eq!(include_str!("../src/rules.json"), source);
    let source: Value = serde_json::from_str(source)?;
    assert_eq!(serde_json::to_value(app_rules())?, source["codes"]);
    for rule in app_rules() {
        assert_eq!(json!(rule.code), rule.code.as_str());
    }
    Ok(())
}

#[test]
fn categories() -> Result<(), Failure> {
    let source = include_str!("../../../spec/app-spec/categories.json");
    let source: Vec<String> = serde_json::from_str(source)?;
    assert_eq!(source, APP_CATEGORIES);
    Ok(())
}

fn patterns(schema: &Map<String, Value>, found: &mut Vec<String>) {
    for (key, value) in schema {
        match value {
            Value::String(pattern) if key == "pattern" => found.push(pattern.clone()),
            Value::Object(block) => patterns(block, found),
            Value::Array(entries) => {
                let blocks = entries.iter().filter_map(Value::as_object);
                blocks.for_each(|block| patterns(block, found));
            }
            _ => {}
        }
    }
}

#[test]
fn every_pattern_compiles() -> Result<(), Failure> {
    let source = include_str!("../../../spec/app-spec/schema.json");
    assert_eq!(APP_DOCUMENT_SCHEMA, source);
    let schema: Map<String, Value> = serde_json::from_str(source)?;
    let mut found = Vec::new();
    patterns(&schema, &mut found);
    assert!(found.len() > 40);
    for pattern in found {
        regex::Regex::new(&pattern)?;
    }
    Ok(())
}
