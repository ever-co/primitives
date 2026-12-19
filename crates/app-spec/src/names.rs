// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::block::{Block, Field};
use crate::issues::{AppIssueCode as Code, AppIssueLevel, AppParam};
use crate::rules::Rules;
use serde_json::Value;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

/// Values that every app gets from the platform. A new one is a breaking change for documents that have
/// the name.
const PLATFORM: [&str; 8] = [
    "EVER",
    "EVER_APP_ID",
    "EVER_APP_TOKEN",
    "EVER_APP_URL",
    "EVER_ENVIRONMENT",
    "EVER_GATEWAY_URL",
    "EVER_KEYS_URL",
    "EVER_SERVICES_URL",
];
const PLATFORM_PREFIX: &str = "EVER_WORKS_";
/// Every app has these two, so the document cannot say what they mean.
const BUILT_IN_ROLES: [&str; 2] = ["admin", "user"];

/// What an app gets for a need in any of its forms: the name itself, or the name with an ending.
fn endings_of(kind: &str) -> &'static [&'static str] {
    match kind {
        "app" | "cache" => &["_URL"],
        "files" => &["", "_ENDPOINT", "_BUCKET", "_KEY", "_SECRET"],
        "keyValue" | "sql" => &["", "_URL"],
        "outbound" => &[],
        "vectors" => &["", "_URL", "_KEY"],
        _ => &[""],
    }
}

/// The block of `dependencies` that is the short form of a need.
fn short_form_of(need: Block<'_>) -> Option<&'static str> {
    match need.text("type").given()? {
        "sql" => {
            let engines = need.list("engines").given()?;
            let is_postgres = |engine: &Value| engine == "postgres" || engine == "any";
            engines.iter().any(is_postgres).then_some("postgres")
        }
        "cache" => Some("redis"),
        "files" => Some("objectStorage"),
        _ => None,
    }
}

/// The name of a need or a component as a variable.
fn as_variable(name: &str) -> String {
    name.to_ascii_uppercase().replace('-', "_")
}

fn platform_name(name: &str) -> Option<&'static str> {
    PLATFORM.into_iter().find(|one| *one == name)
}

/// Every name in the app's environment, with the place that gives it.
type Taken = BTreeMap<String, String>;

impl<'a> Rules<'a> {
    /// The names of one list of a block. `taken` has names that other entries take without writing them.
    fn unique(&mut self, place: &str, block: Block<'a>, list: &str, key: &str, taken: &Taken) {
        let mut first: BTreeMap<&str, String> = BTreeMap::new();
        for (at, entry) in block.blocks(list) {
            let Field::Given(name) = entry.text(key) else {
                continue;
            };
            let path = format!("{place}{list}/{at}/{key}");
            if let Some(other) = taken.get(name).or_else(|| first.get(name)) {
                let other = other.as_str().into();
                self.report(Code::DuplicateName, &path, [("other", other)]);
            }
            first.entry(name).or_insert(format!("/spec/{path}"));
        }
    }

    /// A name that means something else already. A document of version 1 stays valid. There the value of
    /// the platform wins.
    fn clash(&mut self, path: &str, other: &str, ending: &'static str) {
        self.report(Code::ReservedName, path, [("other", other.into())]);
        let is_old = self.version == 1;
        if let Some(issue) = self.issues.last_mut() {
            if !ending.is_empty() {
                issue.params.insert("ending", ending.into());
            }
            if is_old {
                issue.level = AppIssueLevel::Warning;
            }
        }
    }

    /// The names of some settings.
    fn setting_names(&mut self, place: &str, block: Block<'a>, taken: &mut Taken) {
        for (at, entry) in block.blocks("env") {
            let Field::Given(name) = entry.text("name") else {
                continue;
            };
            let path = format!("{place}env/{at}/name");
            if let Some(other) = platform_name(name) {
                self.clash(&path, other, "");
            } else if name.starts_with(PLATFORM_PREFIX) {
                if self.version == 1 {
                    let params = [("prefix", AppParam::from(PLATFORM_PREFIX))];
                    self.report(Code::ReservedEnvName, &path, params);
                } else {
                    self.clash(&path, &format!("{PLATFORM_PREFIX}*"), "");
                }
            }
            let kind = entry.block("generate").then(|made| made.text("kind"));
            let public = (kind == Field::Given("keypair")).then(|| format!("{name}_PUBLIC"));
            for variable in [Some(name.to_owned()), public].into_iter().flatten() {
                taken.entry(variable).or_insert(format!("/spec/{path}"));
            }
        }
    }

    /// The names that the needs of the app give to its environment, and needs that are there twice.
    fn need_names(&mut self, taken: &mut Taken) {
        let short = self.spec.block("dependencies");
        let mut seen = BTreeSet::new();
        for (at, need) in self.spec.blocks("needs") {
            if let Some(block) = short_form_of(need)
                && short.then(|short| short.block(block)).given().is_some()
            {
                let other = format!("/spec/dependencies/{block}");
                let params = [("other", other.into())];
                self.report(Code::NeedDeclaredTwice, &format!("needs/{at}"), params);
            }
            let (Field::Given(name), Field::Given(kind)) = (need.text("name"), need.text("type"))
            else {
                continue;
            };
            if !seen.insert(name) {
                continue;
            }
            let path = format!("needs/{at}/name");
            for ending in endings_of(kind) {
                match taken.entry(as_variable(name) + ending) {
                    Entry::Vacant(place) => drop(place.insert(format!("/spec/{path}"))),
                    Entry::Occupied(other) => self.clash(&path, other.get(), ending),
                }
            }
        }
    }

    /// Check that every name stands for one thing.
    pub(crate) fn names(&mut self) {
        let spec = self.spec;
        let nothing = Taken::new();
        for list in ["components", "jobs", "cron", "smoke", "checks", "needs"] {
            self.unique("", spec, list, "name", &nothing);
        }
        let mut public = Taken::new();
        for (at, entry) in spec.blocks("env") {
            let kind = entry.block("generate").then(|made| made.text("kind"));
            if let (Field::Given("keypair"), Field::Given(name)) = (kind, entry.text("name")) {
                let path = format!("/spec/env/{at}/name");
                public.entry(format!("{name}_PUBLIC")).or_insert(path);
            }
        }
        self.unique("", spec, "env", "name", &public);
        let lists = [
            ("access", "roles", "name"),
            ("ai", "classes", "name"),
            ("events", "emits", "name"),
            ("desktop", "shortcuts", "id"),
        ];
        for (block, list, key) in lists {
            if let Field::Given(found) = spec.block(block) {
                self.unique(&format!("{block}/"), found, list, key, &nothing);
            }
        }

        let mut taken: Taken = PLATFORM
            .map(|name| (name.to_owned(), name.to_owned()))
            .into();
        self.setting_names("", spec, &mut taken);
        // The settings of a chosen environment are in this block already, and the others do not count.
        let mut others = (!spec.has("environments")).then(Taken::new);
        for (block, lists) in [
            ("environments", &["env", "components", "cron"][..]),
            ("targets", &["needs", "components"]),
        ] {
            for (name, found) in self.source.members(block) {
                let place = format!("{block}/{name}/");
                for list in lists {
                    self.unique(&place, found, list, "name", &nothing);
                }
                self.setting_names(&place, found, others.as_mut().unwrap_or(&mut taken));
            }
        }
        for (at, entry) in spec.blocks("components") {
            let name = entry.text("name").given().map(as_variable);
            if let Some(other) = name.as_deref().and_then(platform_name) {
                self.clash(&format!("components/{at}/name"), other, "");
            }
        }
        if let Field::Given(access) = spec.block("access") {
            for (at, role) in access.blocks("roles") {
                let name = role.text("name").given();
                if let Some(name) = name.filter(|name| BUILT_IN_ROLES.contains(name)) {
                    self.clash(&format!("access/roles/{at}/name"), name, "");
                }
            }
        }
        self.need_names(&mut taken);
    }
}
