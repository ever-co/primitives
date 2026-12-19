// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::access::LEVELS;
use crate::form::{app_spec_version_of, is_secret_setting, step};
use crate::issues::{AppIssue, AppParam};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// Where an app runs. A place that the document says nothing about changes nothing.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AppPlace<'a> {
    /// Kind of the target, such as `node`.
    pub target: Option<&'a str>,
    /// Name of the environment, such as `staging`.
    pub environment: Option<&'a str>,
}

/// Places in a resolved document that come from another place of the original, as JSON Pointers.
pub type AppOrigins = BTreeMap<String, String>;

#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedDocument {
    /// The document with all changes in it, and without the blocks `targets` and `environments`.
    pub document: Value,
    pub origins: AppOrigins,
}

type Fields = Map<String, Value>;

/// Lists in which an entry of a change replaces the one with its name, or comes at the end.
const LISTS_WITH_NAMES: [&str; 3] = ["env", "args", "services"];

/// The changes for one target or environment. A name that starts with `x-` is a note.
fn changes_of<'a>(spec: &'a Fields, blocks: &str, name: &str) -> Option<&'a Fields> {
    let blocks = spec.get(blocks).filter(|_| !name.starts_with("x-"))?;
    blocks.as_object()?.get(name)?.as_object()
}

/// The position of the first entry with each name.
fn positions_of(list: &[Value]) -> BTreeMap<String, usize> {
    let mut found = BTreeMap::new();
    for (at, entry) in list.iter().enumerate() {
        if let Some(name) = entry.get("name").and_then(Value::as_str) {
            found.entry(name.to_owned()).or_insert(at);
        }
    }
    found
}

/// Why a setting of the document is a secret.
struct Secret {
    value: Value,
    /// Place of the field that says so.
    from: String,
}

/// The settings that are secrets. If a name stands twice, one of them is enough.
fn secrets_of(settings: &Value, place: &str) -> BTreeMap<String, Secret> {
    let mut found = BTreeMap::new();
    let settings = settings.as_array().map(Vec::as_slice).unwrap_or_default();
    for (at, entry) in settings.iter().enumerate() {
        if let Some(name) = entry.get("name").and_then(Value::as_str)
            && is_secret_setting(entry)
        {
            let mark = entry.get("secret").filter(|mark| **mark != false);
            let field = mark.map_or("generate", |_| "secret");
            found.entry(name.to_owned()).or_insert_with(|| Secret {
                value: mark.cloned().unwrap_or(Value::Bool(true)),
                from: format!("{place}/{at}/{field}"),
            });
        }
    }
    found
}

/// The named fields of a change. Everything else has no effect.
fn pick(changes: &Fields, names: &[&str]) -> Fields {
    let found = changes
        .iter()
        .filter(|(name, _)| names.contains(&name.as_str()));
    found
        .map(|(name, change)| (name.clone(), change.clone()))
        .collect()
}

#[derive(Default)]
struct Resolver(AppOrigins);

impl Resolver {
    /// Put changes into a block. It keeps what they do not name.
    fn merge(&mut self, own: &mut Fields, place: &str, changes: &Fields, from: &str) {
        for (name, change) in changes {
            if name.starts_with("x-") {
                continue;
            }
            let (to, other) = (step(place, name), step(from, name));
            if LISTS_WITH_NAMES.contains(&name.as_str()) {
                let list = own
                    .entry(name.as_str())
                    .or_insert_with(|| Value::Array(Vec::new()));
                let secrets = match name.as_str() {
                    "env" => secrets_of(list, &to),
                    _ => BTreeMap::new(),
                };
                self.merge_entries(list, &to, change, &other, &secrets);
                continue;
            }
            match own.get_mut(name) {
                // A form takes only its own block, so nothing of the other form may be left.
                Some(Value::Object(old)) if name != "runtime" => {
                    if let Value::Object(change) = change {
                        self.merge(old, &to, change, &other);
                    }
                }
                _ => {
                    own.insert(name.clone(), change.clone());
                    self.0.insert(to, other);
                }
            }
        }
    }

    fn merge_entries(
        &mut self,
        own: &mut Value,
        place: &str,
        changes: &Value,
        from: &str,
        secrets: &BTreeMap<String, Secret>,
    ) {
        let Value::Array(own) = own else {
            return;
        };
        let Value::Array(changes) = changes else {
            // One unknown entry stands for all that may be meant.
            let to = step(place, &own.len().to_string());
            self.0.insert(to, from.to_owned());
            own.push(Value::Null);
            return;
        };
        let (positions, first) = (positions_of(own), positions_of(changes));
        for (other, entry) in changes.iter().enumerate() {
            let name = entry.get("name").and_then(Value::as_str);
            if name.is_some_and(|name| first.get(name) != Some(&other)) {
                continue;
            }
            let at = name.and_then(|name| positions.get(name).copied());
            let at = at.unwrap_or(own.len());
            let to = step(place, &at.to_string());
            let mut entry = entry.clone();
            // A forgotten word in an environment must not show the value.
            if let Some(hidden) = name.and_then(|name| secrets.get(name))
                && let Value::Object(entry) = &mut entry
                && entry.get("secret") != Some(&Value::Bool(true))
            {
                entry.insert("secret".to_owned(), hidden.value.clone());
                self.0.insert(to.clone() + "/secret", hidden.from.clone());
            }
            self.0.insert(to, step(from, &other.to_string()));
            match own.get_mut(at) {
                Some(old) => *old = entry,
                None => own.push(entry),
            }
        }
    }

    /// Change the named fields in entries that the document has.
    fn change_entries(
        &mut self,
        spec: &mut Fields,
        list: &str,
        changes: &Fields,
        from: &str,
        names: &[&str],
    ) {
        let (Some(Value::Array(own)), Some(Value::Array(others))) =
            (spec.get_mut(list), changes.get(list))
        else {
            return;
        };
        let positions = positions_of(own);
        for (name, other) in positions_of(others) {
            let at = positions.get(&name).copied();
            let entry = at.and_then(|at| Some((at, own.get_mut(at)?.as_object_mut()?)));
            let change = others.get(other).and_then(Value::as_object);
            if let (Some((at, entry)), Some(change)) = (entry, change) {
                let (to, from) = (
                    format!("/spec/{list}/{at}"),
                    format!("{from}/{list}/{other}"),
                );
                self.merge(entry, &to, &pick(change, names), &from);
            }
        }
    }

    /// Only fewer people. What lets in more people is a mistake, and it stays without effect.
    fn change_access(&mut self, spec: &mut Fields, changes: &Fields, from: &str) {
        let level = |block: &Fields| match block.get("default") {
            Some(level) => level.as_str().map(str::to_owned),
            None => Some("members".to_owned()),
        };
        let own = match spec.get("access") {
            Some(Value::Object(access)) => level(access),
            Some(_) => return,
            None => level(&Fields::new()),
        };
        let Some(Value::Object(change)) = changes.get("access") else {
            return;
        };
        let change = pick(change, &["default"]);
        let wanted = change.get("default").and_then(Value::as_str);
        let width = |level: Option<&str>| LEVELS.iter().position(|one| Some(*one) == level);
        let (Some(own), Some(wanted)) = (width(own.as_deref()), width(wanted)) else {
            return;
        };
        if wanted > own {
            return;
        }
        let access = spec
            .entry("access")
            .or_insert_with(|| Value::Object(Fields::new()));
        if let Value::Object(access) = access {
            self.merge(access, "/spec/access", &change, &format!("{from}/access"));
        }
    }
}

/// Put the changes for a place into the block `spec`.
pub(crate) fn resolve_spec(source: &Fields, place: AppPlace<'_>) -> (Fields, AppOrigins) {
    let mut resolver = Resolver::default();
    let fields = source.iter();
    let fields = fields.filter(|(name, _)| !["targets", "environments"].contains(&name.as_str()));
    let mut spec: Fields = fields
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect();
    let changes = |blocks, name: Option<&str>| {
        let name = name?;
        let changes = changes_of(source, blocks, name)?;
        Some((changes, step(&format!("/spec/{blocks}"), name)))
    };
    if let Some((changes, from)) = changes("targets", place.target) {
        let blocks = pick(changes, &["runtime", "build"]);
        resolver.merge(&mut spec, "/spec", &blocks, &from);
        resolver.change_entries(&mut spec, "needs", changes, &from, &["engines"]);
        let names = ["resources", "replicas"];
        resolver.change_entries(&mut spec, "components", changes, &from, &names);
    }
    if let Some((changes, from)) = changes("environments", place.environment) {
        resolver.merge(&mut spec, "/spec", &pick(changes, &["env"]), &from);
        resolver.change_access(&mut spec, changes, &from);
        resolver.change_entries(&mut spec, "components", changes, &from, &["resources"]);
        resolver.change_entries(&mut spec, "cron", changes, &from, &["enabled"]);
    }
    (spec, resolver.0)
}

/// The document as it is for one place: first with the changes for the target, then with those for the
/// environment, which have the last word. A block keeps the fields that a change does not name. In
/// `env`, `build.args` and `build.services` an entry replaces the one with its name, or comes at the
/// end. Only `runtime` is replaced as a whole. A setting that is a secret in the document stays one.
///
/// Check the document first, this function does not look for mistakes. A document of version 1 has no
/// changes and comes back as it is.
#[must_use]
pub fn resolve_document(document: &Value, place: AppPlace<'_>) -> ResolvedDocument {
    let mut resolved = ResolvedDocument {
        document: document.clone(),
        origins: AppOrigins::new(),
    };
    if app_spec_version_of(document) != Some(1)
        && let Some(Value::Object(spec)) = resolved.document.get_mut("spec")
    {
        (*spec, resolved.origins) = resolve_spec(spec, place);
    }
    resolved
}

/// The place in the original document for a place in the resolved one.
#[must_use]
pub fn origin_of(origins: &AppOrigins, path: &str) -> String {
    let mut end = path.len();
    while let Some(start) = path.get(..end).filter(|start| !start.is_empty()) {
        if let Some(from) = origins.get(start) {
            return from.clone() + &path[end..];
        }
        end = start.rfind('/').unwrap_or_default();
    }
    path.to_owned()
}

/// The same issue with the places of the original document.
pub(crate) fn issue_at_origin(mut issue: AppIssue, origins: &AppOrigins) -> AppIssue {
    issue.path = origin_of(origins, &issue.path);
    for name in ["other", "covers", "entries"] {
        if let Some(AppParam::Text(places)) = issue.params.get_mut(name) {
            let found: Vec<String> = places
                .split(", ")
                .map(|place| origin_of(origins, place))
                .collect();
            *places = found.join(", ");
        }
    }
    if let Some(fix) = &mut issue.fix {
        fix.path = origin_of(origins, &fix.path);
    }
    issue
}
