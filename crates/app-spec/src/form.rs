// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::issues::{AppFix, AppIssue, AppIssueCode, AppParam, issue_of, newest_app_spec_version};
use regex::Regex;
use serde::Deserialize;
use serde_json::{Map, Value};
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::{LazyLock, OnceLock};

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Object,
    Array,
    String,
    Integer,
    Number,
    Boolean,
}

impl Kind {
    const fn name(self) -> &'static str {
        match self {
            Self::Object => "a block with fields",
            Self::Array => "a list",
            Self::String => "a text",
            Self::Integer => "a whole number",
            Self::Number => "a number",
            Self::Boolean => "`true` or `false`",
        }
    }

    fn fits(self, value: &Value) -> bool {
        match self {
            Self::Object => value.is_object(),
            Self::Array => value.is_array(),
            Self::String => value.is_string(),
            Self::Integer => value.as_f64().is_some_and(|number| number.fract() == 0.0),
            Self::Number => value.is_number(),
            Self::Boolean => value.is_boolean(),
        }
    }
}

#[derive(Deserialize)]
#[serde(from = "String")]
struct Pattern {
    source: String,
    compiled: OnceLock<Regex>,
}
impl From<String> for Pattern {
    fn from(source: String) -> Self {
        Self {
            source,
            compiled: OnceLock::new(),
        }
    }
}
impl Pattern {
    fn matches(&self, text: &str) -> bool {
        let compile = || match Regex::new(&self.source) {
            Ok(regex) => regex,
            Err(error) => panic!("invalid pattern: {error}"),
        };
        self.compiled.get_or_init(compile).is_match(text)
    }
}

#[derive(Deserialize)]
struct Only {
    pattern: Pattern,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Others {
    Allowed(bool),
    Like(Box<Schema>),
}

/// The part of JSON Schema that the schema of this crate uses. A test keeps it to that.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Schema {
    #[serde(default, rename = "$defs")]
    defs: BTreeMap<String, Schema>,
    #[serde(rename = "$ref")]
    reference: Option<String>,
    #[serde(rename = "type")]
    kind: Option<Kind>,
    #[serde(rename = "enum")]
    one_value_of: Option<Vec<Value>>,
    #[serde(rename = "const")]
    only_value: Option<Value>,
    #[serde(default)]
    properties: BTreeMap<String, Schema>,
    #[serde(default)]
    required: Vec<String>,
    additional_properties: Option<Others>,
    property_names: Option<Only>,
    items: Option<Box<Schema>>,
    min_items: Option<u32>,
    max_items: Option<u32>,
    min_length: Option<u32>,
    max_length: Option<u32>,
    minimum: Option<u32>,
    maximum: Option<u32>,
    pattern: Option<Pattern>,
    not: Option<Only>,
    /// One schema for each kind of need. The `type` decides.
    one_of: Option<Vec<Schema>>,
    /// Schemas of different types.
    any_of: Option<Vec<Schema>>,
    /// The version of the format that brought this field.
    #[serde(rename = "x-since")]
    since: Option<u32>,
    /// Code of an issue for a text of the wrong form, and for an unknown field.
    #[serde(rename = "x-code")]
    code: Option<AppIssueCode>,
    #[serde(rename = "x-unknown")]
    unknown: Option<AppIssueCode>,
    #[serde(skip)]
    known: OnceLock<KnownFields>,
}

struct KnownFields {
    list: String,
    /// The letters of each field, in the order of the names.
    letters: Vec<Vec<char>>,
}

impl Schema {
    /// The fields of this block, prepared only once.
    fn known(&self) -> &KnownFields {
        self.known.get_or_init(|| {
            let names: Vec<&str> = self.properties.keys().map(String::as_str).collect();
            KnownFields {
                list: names.join(", "),
                letters: names.into_iter().map(letters_of).collect(),
            }
        })
    }
}

/// An issue. For an unknown field also the schema of its block, so that `with_hint` can look for a
/// similar name.
pub(crate) struct Finding {
    pub(crate) issue: AppIssue,
    block: Option<&'static Schema>,
}
impl From<AppIssue> for Finding {
    fn from(issue: AppIssue) -> Self {
        Self { issue, block: None }
    }
}

/// The JSON Schema of the document as text, for editors and for other checks.
pub const APP_DOCUMENT_SCHEMA: &str = include_str!("schema.json");

static ROOT: LazyLock<Schema> = LazyLock::new(|| match serde_json::from_str(APP_DOCUMENT_SCHEMA) {
    Ok(schema) => schema,
    Err(error) => panic!("invalid schema: {error}"),
});

/// Add one step to a JSON Pointer.
pub(crate) fn step(path: &str, key: &str) -> String {
    format!("{path}/{}", key.replace('~', "~0").replace('/', "~1"))
}

fn distance(a: &[char], b: &[char]) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, letter) in a.iter().enumerate() {
        let mut next = vec![i + 1];
        for (j, other) in b.iter().enumerate() {
            let changed = row[j] + usize::from(letter != other);
            next.push(changed.min(next[j] + 1).min(row[j + 1] + 1));
        }
        row = next;
    }
    row[b.len()]
}

fn letters_of(text: &str) -> Vec<char> {
    text.to_ascii_lowercase().chars().collect()
}

impl Finding {
    /// Name the known field that is written most alike, without letter case. At most a third of it may
    /// differ.
    pub(crate) fn with_hint(mut self) -> AppIssue {
        let (Some(block), Some(AppParam::Text(name))) = (self.block, self.issue.params.get("name"))
        else {
            return self.issue;
        };
        let given = letters_of(name);
        let fields = block.properties.keys().zip(&block.known().letters);
        let candidates = fields.filter_map(|(name, letters)| {
            let most = letters.len().div_ceil(3);
            if letters.len().abs_diff(given.len()) > most {
                return None;
            }
            let found = distance(&given, letters);
            (found <= most).then_some((found, name.as_str()))
        });
        if let Some((_, closest)) = candidates.min() {
            self.issue.params.insert("closest", closest.into());
        }
        self.issue
    }
}

const HIGHEST_VERSION: u32 = 1000;

/// The version that a document states. `None` when the statement is no version.
#[must_use]
pub fn app_spec_version_of(document: &Value) -> Option<u32> {
    let stated = document
        .get("spec")
        .and_then(|spec| spec.get("appSpecVersion"));
    let Some(version) = stated else {
        return Some(1);
    };
    let version = version.as_f64()?;
    (1..=HIGHEST_VERSION).find(|&known| f64::from(known) == version)
}

/// The environments of a document with their names, in the order of the names. A key that starts with
/// `x-` is a note of the author. Nobody has checked it and nothing may act on it, so it is left out.
/// Check the document first.
#[must_use]
pub fn environments_of(document: &Value) -> Vec<(&str, &Map<String, Value>)> {
    let environments = document
        .get("spec")
        .and_then(|spec| spec.get("environments"))
        .and_then(Value::as_object);
    let mut found: Vec<_> = environments
        .into_iter()
        .flatten()
        .filter(|(name, _)| !name.starts_with("x-"))
        .filter_map(|(name, environment)| Some((name.as_str(), environment.as_object()?)))
        .collect();
    found.sort_by_key(|&(name, _)| name);
    found
}

/// Whether a setting of `env` is a secret. A generated value always is, so never read the field `secret`
/// alone. If that field is not a plain `false`, the setting counts as a secret.
#[must_use]
pub fn is_secret_setting(setting: &Value) -> bool {
    let secret = setting.get("secret");
    setting.get("generate").is_some() || secret.is_some_and(|secret| secret != &Value::Bool(false))
}

fn same(left: &Value, right: &Value) -> bool {
    match (left.as_f64(), right.as_f64()) {
        (Some(left), Some(right)) => left == right,
        _ => left == right,
    }
}

fn written(value: &Value) -> Cow<'_, str> {
    match value {
        Value::String(text) => text.into(),
        other => other.to_string().into(),
    }
}

struct Check {
    version: u32,
    findings: Vec<Finding>,
}

/// Every step gives the value as the rules may read it: a wrong one is null, so that no rule judges it
/// again, and fields that the schema does not know are left out.
impl Check {
    fn report<const N: usize>(
        &mut self,
        code: AppIssueCode,
        path: &str,
        params: [(&'static str, AppParam); N],
    ) -> Value {
        self.findings.push(issue_of(code, path, params).into());
        Value::Null
    }

    fn wrong_type(&mut self, path: &str, expected: &str) -> Value {
        let params = [("expected", expected.into())];
        self.report(AppIssueCode::InvalidType, path, params)
    }

    /// Whether the value lies between both limits.
    fn range(
        &mut self,
        path: &str,
        what: &str,
        value: f64,
        least: Option<u32>,
        most: Option<u32>,
    ) -> bool {
        let below = least.filter(|&least| value < f64::from(least));
        let above = most.filter(|&most| value > f64::from(most));
        for (bound, limit) in [("at least", below), ("at most", above)] {
            if let Some(limit) = limit {
                let params = [
                    ("what", what.into()),
                    ("bound", bound.into()),
                    ("limit", limit.into()),
                ];
                self.report(AppIssueCode::OutOfRange, path, params);
            }
        }
        below.is_none() && above.is_none()
    }

    fn unknown(&mut self, schema: &'static Schema, key: &str, path: &str) {
        let name = ("name", key.into());
        if self.version > newest_app_spec_version() {
            self.report(AppIssueCode::UnknownFieldNewerVersion, path, [name]);
        } else if let Some(code) = schema.unknown {
            let allowed = schema.known().list.as_str();
            self.report(code, path, [name, ("allowed", allowed.into())]);
        } else {
            self.report(AppIssueCode::UnknownField, path, [name]);
            if let Some(finding) = self.findings.last_mut() {
                finding.block = Some(schema);
            }
        }
    }

    fn fields(&mut self, schema: &'static Schema, value: &Map<String, Value>, path: &str) -> Value {
        let mut checked = Map::new();
        for name in &schema.required {
            if !value.contains_key(name) {
                let params = [("name", name.as_str().into())];
                self.report(AppIssueCode::Required, &step(path, name), params);
            }
        }
        for (key, child) in value {
            let place = step(path, key);
            let found = match (schema.properties.get(key), &schema.additional_properties) {
                (Some(own), _) if own.since.unwrap_or(1) > self.version => {
                    let params = [("name", key.as_str().into())];
                    let fix = AppFix {
                        path: "/spec/appSpecVersion".to_owned(),
                        value: 2.into(),
                    };
                    self.report(AppIssueCode::NeedsSpecVersion2, &place, params);
                    self.suggest(fix)
                }
                (Some(own), _) => self.visit(own, child, &place),
                (None, None | Some(Others::Allowed(true))) => continue,
                // A note of the author, also where the keys are names, such as those of environments.
                // Nothing may act on it.
                (None, _) if key.starts_with("x-") => continue,
                (None, Some(Others::Allowed(false))) => {
                    self.unknown(schema, key, &place);
                    continue;
                }
                (None, Some(Others::Like(like))) => {
                    let names = schema.property_names.as_ref();
                    if names.is_some_and(|names| !names.pattern.matches(key)) {
                        self.report(AppIssueCode::Pattern, &place, []);
                        continue;
                    }
                    self.visit(like, child, &place)
                }
            };
            checked.insert(key.clone(), found);
        }
        Value::Object(checked)
    }

    /// Say how the last issue can be settled.
    fn suggest(&mut self, fix: AppFix) -> Value {
        if let Some(finding) = self.findings.last_mut() {
            finding.issue.fix = Some(fix);
        }
        Value::Null
    }

    /// A block whose `type` says which of the schemas holds.
    fn one_of(&mut self, schemas: &'static [Schema], value: &Value, path: &str) -> Value {
        let Some(fields) = value.as_object() else {
            return self.wrong_type(path, Kind::Object.name());
        };
        let place = step(path, "type");
        let Some(stated) = fields.get("type") else {
            return self.report(AppIssueCode::Required, &place, [("name", "type".into())]);
        };
        let kind_of = |schema: &Schema| schema.properties.get("type")?.only_value.clone();
        match schemas
            .iter()
            .find(|one| kind_of(one).as_ref() == Some(stated))
        {
            Some(chosen) => self.visit(chosen, value, path),
            None => {
                let kinds: Vec<Value> = schemas.iter().filter_map(kind_of).collect();
                self.wrong_value(&kinds, &place)
            }
        }
    }

    fn wrong_value(&mut self, allowed: &[Value], path: &str) -> Value {
        let mut names: Vec<Cow<'_, str>> = Vec::new();
        for name in allowed.iter().map(written) {
            if !names.contains(&name) {
                names.push(name);
            }
        }
        let params = [("allowed", names.join(", ").into())];
        self.report(AppIssueCode::InvalidEnum, path, params)
    }

    /// YAML reads a version without quotes as a number.
    fn suggest_quotes(&mut self, allowed: &[Value], value: &Value) {
        let Some(number) = value.as_f64() else {
            return;
        };
        let mut texts = allowed.iter().filter_map(Value::as_str);
        let meant = texts.find(|text| text.parse() == Ok(number));
        if let (Some(text), Some(finding)) = (meant, self.findings.last_mut()) {
            let issue = &mut finding.issue;
            issue.params.insert("quoted", format!("\"{text}\"").into());
            issue.fix = Some(AppFix {
                path: issue.path.clone(),
                value: text.into(),
            });
        }
    }

    fn visit(&mut self, schema: &'static Schema, value: &Value, path: &str) -> Value {
        if let Some(reference) = &schema.reference {
            let name = reference.trim_start_matches("#/$defs/");
            return match ROOT.defs.get(name) {
                Some(schema) => self.visit(schema, value, path),
                None => panic!("the schema has no {name}"),
            };
        }
        if let Some(schemas) = &schema.any_of {
            let fits = |one: &&Schema| one.kind.is_some_and(|kind| kind.fits(value));
            if let Some(fitting) = schemas.iter().find(fits) {
                return self.visit(fitting, value, path);
            }
            let kinds = schemas.iter().filter_map(|one| one.kind);
            let names: Vec<&str> = kinds.map(Kind::name).collect();
            return self.wrong_type(path, &names.join(" or "));
        }
        if let Some(schemas) = &schema.one_of {
            return self.one_of(schemas, value, path);
        }
        let only = schema.only_value.as_ref().map(std::slice::from_ref);
        if let Some(allowed) = schema.one_value_of.as_deref().or(only) {
            if let Some(found) = allowed.iter().find(|one| same(one, value)) {
                // The number 404 and the text "404" are one word.
                let word = Value::String(written(found).into_owned());
                return if allowed.contains(&word) {
                    word
                } else {
                    found.clone()
                };
            }
            self.wrong_value(allowed, path);
            self.suggest_quotes(allowed, value);
            return Value::Null;
        }
        let Some(kind) = schema.kind else {
            return value.clone();
        };
        if !kind.fits(value) {
            return self.wrong_type(path, kind.name());
        }
        let correct = match value {
            Value::Number(number) => {
                let number = number.as_f64().unwrap_or(f64::INFINITY);
                self.range(path, "number", number, schema.minimum, schema.maximum)
            }
            Value::String(text) => self.text(schema, text, path),
            Value::Array(entries) => {
                let (least, most) = (schema.min_items, schema.max_items);
                self.range(path, "number of entries", count(entries.len()), least, most);
                let entries = entries.iter().enumerate();
                let checked = entries.map(|(at, entry)| match &schema.items {
                    Some(items) => self.visit(items, entry, &step(path, &at.to_string())),
                    None => entry.clone(),
                });
                return Value::Array(checked.collect());
            }
            Value::Object(fields) => return self.fields(schema, fields, path),
            Value::Bool(_) | Value::Null => true,
        };
        match kind {
            _ if !correct => Value::Null,
            Kind::Integer => whole(value),
            _ => value.clone(),
        }
    }

    /// Whether the text has the right length and form.
    fn text(&mut self, schema: &Schema, text: &str, path: &str) -> bool {
        let length = count(text.chars().count());
        let (least, most) = (schema.min_length, schema.max_length);
        if !self.range(path, "number of characters", length, least, most) {
            return false;
        }
        let wrong = |pattern: &Pattern| !pattern.matches(text);
        let forbidden = |not: &Only| not.pattern.matches(text);
        let is_wrong = schema.pattern.as_ref().is_some_and(wrong)
            || schema.not.as_ref().is_some_and(forbidden);
        if is_wrong {
            self.report(schema.code.unwrap_or(AppIssueCode::Pattern), path, []);
        }
        !is_wrong
    }
}

/// A whole number without a fraction, because `3000.0` is one too.
fn whole(value: &Value) -> Value {
    let text = value.as_f64().map(|number| format!("{number:.0}"));
    let number = text.and_then(|text| text.parse::<i64>().ok());
    number.map_or_else(|| value.clone(), Value::from)
}

fn count(length: usize) -> f64 {
    u32::try_from(length).map_or(f64::INFINITY, f64::from)
}

/// Compare a document with the schema. The findings are not sorted. The second value is the document as
/// the rules may read it.
pub(crate) fn check_form(document: &Value) -> (Vec<Finding>, Value) {
    let newest = newest_app_spec_version();
    let version = app_spec_version_of(document).unwrap_or(newest);
    let mut check = Check {
        version,
        findings: Vec::new(),
    };
    let checked = check.visit(&ROOT, document, "");
    if version > newest {
        let params = [("version", version.into()), ("newest", newest.into())];
        let code = AppIssueCode::NewerVersionNotEffective;
        check.report(code, "/spec/appSpecVersion", params);
    }
    (check.findings, checked)
}
