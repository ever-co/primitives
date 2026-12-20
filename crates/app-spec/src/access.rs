// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::block::{Block, Field};
use crate::issues::AppIssueCode as Code;
use crate::rules::Rules;
use crate::schedule::is_blank;
use ever_app_route::{PathKind, PathRules, PublicRoute, is_public_route_path, route_path};

/// Who may open an app, from the fewest people to everybody.
pub(crate) const LEVELS: [&str; 4] = ["invited", "members", "signed-in", "public"];

/// The categories in which people find an app.
pub const APP_CATEGORIES: [&str; 15] = [
    "analytics",
    "communication",
    "content",
    "crm",
    "developer-tools",
    "finance",
    "forms",
    "knowledge",
    "marketing",
    "productivity",
    "project-management",
    "scheduling",
    "security",
    "support",
    "other",
];

/// Something that the app may use and that a person is asked for.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AppRight {
    Model,
    Connection,
    Host,
}

/// Whether a public route lets a request for this path through.
fn covers(route: &str, path: &str) -> bool {
    let public_routes = &[PublicRoute {
        path: route,
        methods: None,
        token_only: false,
    }];
    let rules = PathRules {
        public_routes,
        ..PathRules::default()
    };
    let path = path.split(['?', '#']).next().unwrap_or_default();
    route_path(path, "GET", &rules).is_ok_and(|found| found.kind == PathKind::Public)
}

/// The paths that only the platform calls, with their places. The call of a schedule is none of them. It
/// signs in with a secret, so an app that opens all of `/api/*` for tokens can have it there.
fn closed_paths<'a>(spec: Block<'a>) -> Vec<(String, &'a str)> {
    let mut found = Vec::new();
    let mut add = |place: String, path: Field<&'a str>| {
        if let Field::Given(path) = path {
            found.push((place, path));
        }
    };
    if let Field::Given(events) = spec.block("events") {
        for (at, entry) in events.blocks("listens") {
            add(format!("events/listens/{at}/path"), entry.text("path"));
        }
    }
    let mail = spec.block("mail").then(|mail| mail.block("receives"));
    add(
        "mail/receives/path".to_owned(),
        mail.then(|mail| mail.text("path")),
    );
    for (at, need) in spec.blocks("needs") {
        let consumer = need.block("consumer");
        add(
            format!("needs/{at}/consumer/path"),
            consumer.then(|consumer| consumer.text("path")),
        );
    }
    let tools = spec.block("tools").then(|tools| tools.text("mcp"));
    add("tools/mcp".to_owned(), tools);
    found
}

impl<'a> Rules<'a> {
    /// An environment may let in fewer people than the document, and not more.
    pub(crate) fn widths(&mut self) {
        let access = self.source.block("access");
        let level = match access.then(|access| access.text("default")) {
            Field::Absent => Some("members"),
            level => level.given(),
        };
        let width = |level: &str| LEVELS.iter().position(|one| *one == level);
        for (name, environment) in self.source.members("environments") {
            let access = environment.block("access");
            let other = access.then(|access| access.text("default")).given();
            if let (Some(level), Some(other)) = (level, other)
                && width(other) > width(level)
            {
                let path = format!("environments/{name}/access/default");
                let params = [("limit", level.into())];
                self.report(Code::EnvironmentWiderAccess, &path, params);
            }
        }
    }

    /// Check who may open the app, and what it asks a person for.
    pub(crate) fn access(&mut self) {
        let spec = self.spec;
        let access = spec.block("access");
        if access.then(|access| access.text("default")) == Field::Given("public") {
            self.report(Code::PublicAccessProposed, "access/default", []);
        }
        if let Field::Given(sign_in) = access.then(|access| access.block("signIn")) {
            let mode = sign_in.text("mode").given();
            if let Some(mode @ ("headers" | "oidc")) = mode
                && !sign_in.has(mode)
            {
                let params = [("name", mode.into())];
                self.report(Code::Required, &format!("access/signIn/{mode}"), params);
            }
        }
        if let Field::Given(access) = access {
            self.public_routes(access);
        }
        self.purposes();
        if let Field::Given(catalog) = spec.block("catalog") {
            let names = catalog.list("categories").given().unwrap_or_default();
            for (at, name) in names.iter().enumerate() {
                if name
                    .as_str()
                    .is_some_and(|name| !APP_CATEGORIES.contains(&name))
                {
                    let path = format!("catalog/categories/{at}");
                    self.report(Code::CategoryUnknown, &path, []);
                }
            }
        }
    }

    fn public_routes(&mut self, access: Block<'a>) {
        let closed = closed_paths(self.spec);
        for (at, route) in access.blocks("publicRoutes") {
            let Field::Given(path) = route.text("path") else {
                continue;
            };
            let is_narrow = is_public_route_path(path);
            let found = closed
                .iter()
                .find(|(_, one)| is_narrow && covers(path, one));
            if is_narrow && found.is_none() {
                continue;
            }
            let path = format!("access/publicRoutes/{at}/path");
            self.report(Code::PublicRouteTooWide, &path, []);
            if let (Some((place, _)), Some(issue)) = (found, self.issues.last_mut()) {
                let covers = format!("/spec/{place}").into();
                issue.params.insert("covers", covers);
            }
        }
    }

    fn purposes(&mut self) {
        let spec = self.spec;
        if let Field::Given(ai) = spec.block("ai") {
            for (at, class) in ai.blocks("classes") {
                let path = format!("ai/classes/{at}/purpose");
                self.purpose(AppRight::Model, class, "name", &path);
            }
        }
        for (at, connection) in spec.blocks("connections") {
            let path = format!("connections/{at}/purpose");
            self.purpose(AppRight::Connection, connection, "provider", &path);
        }
        for (need, entry) in spec.blocks("needs") {
            let hosts = entry.list("hosts").given().unwrap_or_default();
            for (at, host) in hosts.iter().enumerate() {
                let path = format!("needs/{need}/hosts/{at}");
                if let Some(name) = host.as_str() {
                    self.described(AppRight::Host, name, &path);
                } else if let Some(host) = Block::of(host) {
                    self.purpose(AppRight::Host, host, "host", &format!("{path}/purpose"));
                }
            }
        }
    }

    /// Report a right that says nothing about its purpose.
    fn purpose(&mut self, right: AppRight, entry: Block<'_>, key: &str, path: &str) {
        let is_silent = match entry.text("purpose") {
            Field::Absent => true,
            Field::Wrong => false,
            Field::Given(purpose) => purpose.chars().all(is_blank),
        };
        if let (true, Field::Given(name)) = (is_silent, entry.text(key)) {
            self.described(right, name, path);
        }
    }

    fn described(&mut self, right: AppRight, name: &str, path: &str) {
        let has_description = self.facts.has_description;
        if !has_description.is_some_and(|has_description| has_description(right, name)) {
            self.report(Code::PurposeMissing, path, []);
        }
    }

    /// Check that an app has the block of its form, and nothing that only another form can use.
    pub(crate) fn forms(&mut self) {
        let Field::Given(runtime) = self.spec.block("runtime") else {
            return;
        };
        self.own_block(runtime, "runtime/");
        for (at, other) in runtime.blocks("alternatives") {
            self.own_block(other, &format!("runtime/alternatives/{at}/"));
        }
        match runtime.text("form") {
            Field::Given("static") => {
                // Files answer no call.
                self.forbid("static", self.spec, "", &["jobs", "cron"]);
                for (block, name) in [
                    ("events", "listens"),
                    ("mail", "receives"),
                    ("tools", "mcp"),
                ] {
                    if let Field::Given(found) = self.spec.block(block) {
                        self.forbid("static", found, &format!("{block}/"), &[name]);
                    }
                }
                for (at, need) in self.spec.blocks("needs") {
                    self.forbid("static", need, &format!("needs/{at}/"), &["consumer"]);
                }
            }
            Field::Given("worker") => {
                for (list, names) in [
                    ("components", &["volumes", "runAsUser"][..]),
                    ("jobs", &["command"]),
                    ("cron", &["command"]),
                ] {
                    for (at, entry) in self.spec.blocks(list) {
                        self.forbid("worker", entry, &format!("{list}/{at}/"), names);
                    }
                }
            }
            _ => {}
        }
    }

    fn own_block(&mut self, entry: Block<'_>, path: &str) {
        let form = match entry.text("form") {
            Field::Absent => "container",
            Field::Wrong => return,
            Field::Given(form) => form,
        };
        for name in ["worker", "static"] {
            if name != form {
                self.forbid(form, entry, path, &[name]);
            } else if !entry.has(name) {
                let params = [("name", name.into())];
                self.report(Code::Required, &format!("{path}{name}"), params);
            }
        }
    }

    fn forbid(&mut self, form: &str, entry: Block<'_>, path: &str, names: &[&str]) {
        for name in names.iter().filter(|name| entry.has(name)) {
            let params = [("form", form.into())];
            self.report(Code::FormForbidsField, &format!("{path}{name}"), params);
        }
    }
}
