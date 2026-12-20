// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::access::LEVELS;
use crate::block::{Block, Field};
use crate::form::{app_spec_version_of, check_form};
use crate::issues::fill;
use crate::resolve::{AppPlace, resolve_spec};
use crate::schedule::is_blank;
use ever_app_route::is_public_route_path;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fmt::{self, Write as _};
use std::sync::LazyLock;

/// The kinds in the order in which they are listed.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RightKind {
    Access,
    AdminsMayOpen,
    SignIn,
    PublicRoute,
    PublicFiles,
    TokenRoute,
    ForeignOrigin,
    FrameOrigin,
    CrossOrigin,
    AppCors,
    Model,
    Connection,
    AppConnection,
    Ability,
    Host,
    Browser,
    Event,
    SendsMail,
    ReceivesMail,
    Tools,
    ToolServer,
}

/// Something that an app asks for and a person gives. It is plain data that can be stored as JSON.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Right {
    pub kind: RightKind,
    /// The level, path, need, bucket, origin, class, other service, ability, host or event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Methods of a route, scopes of a connection, or names of tools. Tools without it are all tools of the
    /// app.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<String>>,
    /// What the author of the document says about it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub purposes: Vec<String>,
}

/// Only what is `Added` or `Wider` needs a person.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RightChange {
    Added,
    Wider,
    Narrower,
    Removed,
    Same,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RightLine {
    pub change: RightChange,
    /// What the document asks for. For `Removed` what was given.
    pub right: Right,
    /// What was given in its place, when the change is `Wider` or `Narrower`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub before: Vec<Right>,
    /// The right in an English sentence.
    pub sentence: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Text {
    kind: RightKind,
    sentence: String,
    /// The sentences for single names.
    #[serde(default)]
    names: BTreeMap<String, String>,
    /// The sentence for an empty list of values.
    none: Option<String>,
    /// The sentence without a list of values.
    all: Option<String>,
    /// A preview that nobody vouches for does not get it.
    #[serde(default)]
    withheld: bool,
}

static TEXTS: LazyLock<Vec<Text>> =
    LazyLock::new(|| match serde_json::from_str(include_str!("rights.json")) {
        Ok(texts) => texts,
        Err(error) => panic!("invalid list of rights: {error}"),
    });

fn text_of(kind: RightKind) -> &'static Text {
    match TEXTS.iter().find(|text| text.kind == kind) {
        Some(text) => text,
        None => panic!("the list of rights misses {kind:?}"),
    }
}

/// The right in an English sentence. A product may have its own in other languages.
impl fmt::Display for Right {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = text_of(self.kind);
        let name = self.name.as_deref().unwrap_or_default();
        let by_values = match self.values.as_deref() {
            None => text.all.as_ref(),
            Some([]) => text.none.as_ref(),
            Some(_) => None,
        };
        let sentence = text.names.get(name).or(by_values);
        let sentence = sentence.unwrap_or(&text.sentence);
        let values = self.values.iter().flatten();
        let values: Vec<String> = values.map(|value| format!("`{value}`")).collect();
        let params = [("name", name.into()), ("values", values.join(", ").into())];
        match fill(sentence, &params.into()) {
            Some(sentence) => out.write_str(&sentence),
            None => out.write_str(sentence),
        }
    }
}

impl Right {
    fn new(kind: RightKind, name: Option<&str>) -> Self {
        Self {
            kind,
            name: name.map(str::to_owned),
            values: None,
            purposes: Vec::new(),
        }
    }

    fn is_route(&self) -> bool {
        matches!(self.kind, RightKind::PublicRoute | RightKind::TokenRoute)
    }

    fn width(&self) -> Option<usize> {
        LEVELS
            .iter()
            .position(|level| Some(*level) == self.name.as_deref())
    }

    /// Whether this right reaches as far as the other one, apart from the values.
    fn reaches(&self, other: &Self) -> bool {
        if self.kind != other.kind {
            return false;
        }
        if self.kind == RightKind::Access {
            return self.width() >= other.width();
        }
        let name = self.name.as_deref().unwrap_or_default();
        match name.strip_suffix('*') {
            Some(base) if base.ends_with('/') && self.is_route() => {
                let other = other.name.as_deref();
                other.is_some_and(|other| other.starts_with(base))
            }
            _ => self.name == other.name,
        }
    }

    /// Whether the value is in the list. Without a list every value is.
    fn has(&self, value: &String) -> bool {
        self.values
            .as_ref()
            .is_none_or(|values| values.contains(value))
    }

    /// What both rights give. The reasons are those of this one.
    fn common(&self, other: &Self) -> Option<Self> {
        let narrow = [self, other];
        let mut narrow = narrow.into_iter();
        let narrow = narrow.find(|one| self.reaches(one) && other.reaches(one))?;
        let values = match (&self.values, &other.values) {
            (Some(values), _) => {
                let values = values.iter().filter(|value| other.has(value));
                Some(values.cloned().collect::<Vec<String>>())
            }
            (None, values) => values.clone(),
        };
        let both = Self {
            kind: self.kind,
            name: narrow.name.clone(),
            values,
            purposes: self.purposes.clone(),
        };
        both.is_something().then_some(both)
    }

    /// A right without any value is nothing. Only a connection is the account then.
    fn is_something(&self) -> bool {
        let is_empty = self.values.as_ref().is_some_and(Vec::is_empty);
        !is_empty || text_of(self.kind).none.is_some()
    }

    fn is_covered_by(&self, rights: &[Self]) -> bool {
        let mut around = rights.iter().filter(|one| one.reaches(self)).peekable();
        let Some(values) = &self.values else {
            return around.any(|one| one.values.is_none());
        };
        let around: Vec<&Self> = around.collect();
        let is_given = |value| around.iter().any(|one| one.has(value));
        !around.is_empty() && values.iter().all(is_given)
    }

    /// The same right, whatever the author says about it.
    fn is_same(&self, other: &Self) -> bool {
        (self.kind, &self.name, &self.values) == (other.kind, &other.name, &other.values)
    }
}

/// One entry for each kind and name, in one order.
fn arranged(rights: impl IntoIterator<Item = Right>) -> Vec<Right> {
    let mut found: BTreeMap<(RightKind, Option<String>), Right> = BTreeMap::new();
    for right in rights {
        let first = || Right {
            values: Some(Vec::new()),
            ..Right::new(right.kind, right.name.as_deref())
        };
        let key = (right.kind, right.name.clone());
        let known = found.entry(key).or_insert_with(first);
        // Without a list it is everything.
        known.values = known.values.take().zip(right.values).map(|(old, new)| {
            let mut all = [old, new].concat();
            all.sort();
            all.dedup();
            all
        });
        for purpose in right.purposes {
            if !known.purposes.contains(&purpose) {
                known.purposes.push(purpose);
            }
        }
    }
    found.into_values().filter(Right::is_something).collect()
}

fn texts_of(list: Field<&[Value]>) -> Vec<String> {
    let list = list.given().into_iter().flatten();
    list.filter_map(Value::as_str).map(str::to_owned).collect()
}

/// What the author says about a right in this block.
fn purpose_of(block: Block<'_>) -> Option<&str> {
    let purpose = block.text("purpose").given();
    purpose.filter(|text| !text.chars().all(is_blank))
}

/// The rights of a document while they are collected.
struct Asked(Vec<Right>);

impl Asked {
    fn add(&mut self, kind: RightKind, name: Option<&str>) {
        self.0.push(Right::new(kind, name));
    }

    /// Add a right with a reason.
    fn because(&mut self, kind: RightKind, name: Option<&str>, purpose: Option<&str>) {
        self.0.push(Right {
            purposes: purpose.map(str::to_owned).into_iter().collect(),
            ..Right::new(kind, name)
        });
    }

    /// Add a right with a reason, if its name is correct.
    fn explained(&mut self, kind: RightKind, name: Field<&str>, purpose: Option<&str>) {
        if let Field::Given(name) = name {
            self.because(kind, Some(name), purpose);
        }
    }

    fn access(&mut self, access: Option<Block<'_>>) {
        let text = |name| access.and_then(|access| access.text(name).given());
        let flag = |name| access.and_then(|access| access.flag(name).given());
        let level = text("default").unwrap_or("members");
        self.add(RightKind::Access, Some(level));
        if flag("adminsMayOpen") != Some(false) {
            self.add(RightKind::AdminsMayOpen, None);
        }
        let Some(access) = access else { return };
        let mode = access.block("signIn").then(|sign_in| sign_in.text("mode"));
        if let Some(mode) = mode.given().filter(|mode| *mode != "identity") {
            self.add(RightKind::SignIn, Some(mode));
        }
        for (_, route) in access.blocks("publicRoutes") {
            let path = route.text("path").given();
            // Any other path matches nothing.
            let Some(path) = path.filter(|path| is_public_route_path(path)) else {
                continue;
            };
            let mut methods = match route.list("methods") {
                Field::Given(methods) => texts_of(Field::Given(methods)),
                Field::Absent | Field::Wrong => vec!["GET".to_owned()],
            };
            if methods.iter().any(|method| method == "GET") {
                methods.push("HEAD".to_owned());
            }
            let kind = if route.flag("tokenOnly").given() == Some(true) {
                RightKind::TokenRoute
            } else {
                RightKind::PublicRoute
            };
            self.0.push(Right {
                values: Some(methods),
                ..Right::new(kind, Some(path))
            });
        }
        for origin in texts_of(access.list("foreignOrigins")) {
            self.add(RightKind::ForeignOrigin, Some(&origin));
        }
        for origin in texts_of(access.list("frameable")) {
            self.add(RightKind::FrameOrigin, Some(&origin));
        }
        if text("resourcePolicy") == Some("cross-origin") {
            self.add(RightKind::CrossOrigin, None);
        }
        if text("cors") == Some("app") {
            self.add(RightKind::AppCors, None);
        }
    }

    /// Other services, the computer and other hosts.
    fn outside(&mut self, spec: Block<'_>) {
        if let Field::Given(ai) = spec.block("ai") {
            for (_, class) in ai.blocks("classes") {
                self.explained(RightKind::Model, class.text("name"), purpose_of(class));
            }
        }
        for (_, entry) in spec.blocks("connections") {
            let kind = if entry.text("as").given() == Some("app") {
                RightKind::AppConnection
            } else {
                RightKind::Connection
            };
            let count = self.0.len();
            self.explained(kind, entry.text("provider"), purpose_of(entry));
            for right in self.0.iter_mut().skip(count) {
                right.values = Some(texts_of(entry.list("scopes")));
            }
        }
        let desktop = spec.block("desktop");
        for ability in texts_of(desktop.then(|desktop| desktop.list("abilities"))) {
            self.add(RightKind::Ability, Some(&ability));
        }
        for (_, need) in spec.blocks("needs") {
            match need.text("type").given() {
                Some("files") if need.flag("public").given() == Some(true) => {
                    self.explained(RightKind::PublicFiles, need.text("name"), purpose_of(need));
                }
                Some("browser") => self.because(RightKind::Browser, None, purpose_of(need)),
                _ => {}
            }
            for entry in need.list("hosts").given().unwrap_or_default() {
                let (host, own) = match (entry.as_str(), Block::of(entry)) {
                    (Some(host), _) => (Field::Given(host), None),
                    (_, Some(entry)) => (entry.text("host"), purpose_of(entry)),
                    _ => continue,
                };
                self.explained(RightKind::Host, host, own.or(purpose_of(need)));
            }
        }
    }

    /// What documents of version 1 can ask for too.
    fn services(&mut self, spec: Block<'_>) {
        let Field::Given(services) = spec.block("dependencies") else {
            return;
        };
        let storage = services.block("objectStorage");
        for bucket in texts_of(storage.then(|storage| storage.list("publicBuckets"))) {
            self.add(RightKind::PublicFiles, Some(&bucket));
        }
        if services.block("smtp").given().is_some() {
            self.add(RightKind::SendsMail, None);
        }
    }

    /// Other apps, mail and agents.
    fn inside(&mut self, spec: Block<'_>) {
        if let Field::Given(events) = spec.block("events") {
            for (_, entry) in events.blocks("listens") {
                self.explained(RightKind::Event, entry.text("name"), None);
            }
        }
        if let Field::Given(mail) = spec.block("mail") {
            if mail.flag("sends").given() == Some(true) {
                self.add(RightKind::SendsMail, None);
            }
            if mail.block("receives").given().is_some() {
                self.add(RightKind::ReceivesMail, None);
            }
        }
        if let Field::Given(tools) = spec.block("tools") {
            let include = tools.has("include");
            let include = include.then(|| texts_of(tools.list("include")));
            let is_empty = include.as_ref().is_some_and(Vec::is_empty);
            if tools.text("openapi").given().is_some() && !is_empty {
                self.0.push(Right {
                    values: include,
                    ..Right::new(RightKind::Tools, None)
                });
            }
            if tools.text("mcp").given().is_some() {
                self.add(RightKind::ToolServer, None);
            }
        }
    }
}

/// What a document asks for in one place, with the rights that every app has without asking for less. Check
/// the document first: what is wrong is left out here. The order is always the same, and each kind and name
/// is there once.
#[must_use]
pub fn rights_of(document: &Value, place: AppPlace<'_>) -> Vec<Right> {
    let checked = check_form(document).1;
    let spec = checked.get("spec").and_then(Value::as_object);
    let spec = spec.map(|spec| Value::Object(resolve_spec(spec, place).0));
    let spec = spec.as_ref().and_then(Block::of);
    let mut asked = Asked(Vec::new());
    if let Some(spec) = spec {
        asked.services(spec);
    }
    // Version 1 has no other block that asks for something.
    let spec = spec.filter(|_| app_spec_version_of(document) != Some(1));
    asked.access(spec.and_then(|spec| spec.block("access").given()));
    if let Some(spec) = spec {
        asked.outside(spec);
        asked.inside(spec);
    }
    arranged(asked.0)
}

fn is_access(right: &Right) -> bool {
    right.kind == RightKind::Access
}

/// What counts before a new document. Nobody decided yet who may open an app: then it is there for the
/// members.
fn old_rights(given: Option<&[Right]>) -> Vec<Right> {
    let fresh = || vec![Right::new(RightKind::AdminsMayOpen, None)];
    let mut old = given.map_or_else(fresh, <[Right]>::to_vec);
    if !old.iter().any(is_access) {
        old.push(Right::new(RightKind::Access, Some("members")));
    }
    arranged(old)
}

/// Compare what a document asks for with what was given. Give `None` for a new app: it has only what an empty
/// document asks for. A yes to a line counts for its right with these values and reasons, see `keep_rights`.
#[must_use]
pub fn compare_rights(given: Option<&[Right]>, wanted: &[Right]) -> Vec<RightLine> {
    let old = old_rights(given);
    let next = arranged(wanted.iter().cloned());
    let mut replaced = Vec::new();
    let mut lines = Vec::new();
    let mut add = |change, right: &Right, before: Vec<Right>| {
        lines.push(RightLine {
            change,
            right: right.clone(),
            before,
            sentence: right.to_string(),
        });
    };
    for right in &next {
        if old.iter().any(|one| one.is_same(right)) {
            add(RightChange::Same, right, Vec::new());
            continue;
        }
        let before = old.iter().filter(|one| right.common(one).is_some());
        let before: Vec<Right> = before.cloned().collect();
        let change = if before.is_empty() {
            RightChange::Added
        } else if right.is_covered_by(&old) {
            RightChange::Narrower
        } else {
            RightChange::Wider
        };
        replaced.extend_from_slice(&before);
        add(change, right, before);
    }
    for right in &old {
        if !replaced.contains(right) && !right.is_covered_by(&next) {
            add(RightChange::Removed, right, Vec::new());
        }
    }
    lines.sort_by(|left, right| {
        let key = |line: &RightLine| (line.right.kind, line.right.name.clone());
        key(left).cmp(&key(right))
    });
    lines
}

/// What counts now. A right that became narrower or is gone does so at once. Of one that is new or wider only
/// what was given already, until `accepted` has exactly the right of its line. Who may open the app stays as
/// it was decided, also if the document asks for fewer people now.
#[must_use]
pub fn keep_rights(given: Option<&[Right]>, wanted: &[Right], accepted: &[Right]) -> Vec<Right> {
    let next = arranged(wanted.iter().cloned());
    let agreed = next.iter().filter(|right| accepted.contains(right));
    let old = arranged([old_rights(given), agreed.clone().cloned().collect()].concat());
    let given = given.into_iter().flatten();
    let decided = agreed.chain(given).find(|right| is_access(right));
    let mut kept = Vec::new();
    for right in next.iter().cloned() {
        if let Some(decided) = decided.filter(|_| is_access(&right)) {
            kept.push(decided.clone());
        } else if right.is_covered_by(&old) {
            kept.push(right);
        } else {
            kept.extend(old.iter().filter_map(|one| right.common(one)));
        }
    }
    arranged(kept)
}

/// The rights that a preview may have whose source nobody vouches for: no connections, and nothing that the
/// app does in its own name.
#[must_use]
pub fn preview_rights(rights: &[Right]) -> Vec<Right> {
    let mut rights = arranged(rights.iter().cloned());
    rights.retain(|right| !text_of(right.kind).withheld);
    rights
}

/// A digest of rights, to bind a yes to exactly what a person saw. Take the rights of the lines that need a
/// person. The order does not matter.
#[must_use]
pub fn hash_rights(rights: &[Right]) -> String {
    let rights = arranged(rights.iter().cloned());
    let rights = rights.iter();
    let list = rights.map(|right| (right.kind, &right.name, &right.values, &right.purposes));
    let list: Value = list
        .map(|entry| serde_json::to_value(entry).unwrap_or_default())
        .collect();
    let mut text = String::from("sha256:");
    for byte in Sha256::digest(list.to_string()) {
        // Writing to a string cannot fail.
        let _ = write!(text, "{byte:02x}");
    }
    text
}
