// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::block::{Block, Field};
use crate::generated::{Length, length_of, looks_around, samples_of};
use crate::issues::{AppFix, AppIssueCode as Code, AppParam};
use crate::reference::{Reference, SECRET_OUTPUTS, reference_in, references_in};
use crate::rules::{Rules, by_name, every_has_name, role_of};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const MOST_LEVELS: u32 = 10;
const ANY_SETTING: &str = "a setting of `env` with this name";
/// Which needs have an address. Only another app has one that everybody may know.
const NEEDS_WITH_ADDRESS: [&str; 4] = ["app", "cache", "keyValue", "sql"];
const NEEDS_OF_CONTAINERS: [&str; 2] = ["keyValue", "sql"];

/// What the references need to know about the rest of the app.
struct Sources<'a> {
    /// The position of the first setting with each name.
    positions: BTreeMap<&'a str, usize>,
    needs: BTreeMap<&'a str, Block<'a>>,
    every_need_has_name: bool,
    buckets: BTreeSet<Option<&'a str>>,
}

/// Which settings each setting uses, and which ones use it, by their positions.
struct Links {
    uses: Vec<Vec<usize>>,
    used_by: Vec<Vec<usize>>,
}

/// Whether the document says itself that a setting is a secret.
fn is_marked(setting: Block<'_>) -> bool {
    setting.flag("secret") == Field::Given(true) || setting.has("generate")
}

fn phase_of(setting: Block<'_>) -> Option<&str> {
    match setting.text("phase") {
        Field::Absent => Some("runtime"),
        phase => phase.given(),
    }
}

/// Everything that can be reached from the given places.
fn reachable(mut open: Vec<usize>, steps: &[Vec<usize>]) -> Vec<bool> {
    let mut found = vec![false; steps.len()];
    while let Some(at) = open.pop() {
        if !std::mem::replace(&mut found[at], true) {
            open.extend(&steps[at]);
        }
    }
    found
}

impl<'a> Rules<'a> {
    /// What a reference needs and does not find. `None` when everything is there or nobody can know it.
    fn missing(&self, reference: Reference<'a>, sources: &Sources<'a>) -> Option<String> {
        let expected = match reference {
            Reference::Address => {
                (!self.has_address()).then_some("a component with the role `web`")
            }
            Reference::Commit => {
                let strategy = self
                    .spec
                    .block("build")
                    .then(|build| build.text("strategy"));
                let builds = matches!(strategy, Field::Wrong | Field::Given("dockerfile" | "auto"));
                (!builds && self.runs_containers)
                    .then_some("`dockerfile` or `auto` as `build.strategy`")
            }
            Reference::Component(name) => {
                let fits = match self.components.get(name) {
                    Some(found) => role_of(*found) != Some("worker"),
                    None => !self.complete,
                };
                (!fits).then_some("a component with this name and the role `web`")
            }
            Reference::Setting(name) => {
                let is_known = self.every_setting_has_name && !sources.positions.contains_key(name);
                is_known.then_some(ANY_SETTING)
            }
            Reference::Need(name) => {
                let elsewhere = matches!(self.form, Field::Given(form) if form != "container");
                let fits = match sources.needs.get(name).map(|need| need.text("type")) {
                    Some(Field::Given(kind)) => {
                        NEEDS_WITH_ADDRESS.contains(&kind)
                            && !(elsewhere && NEEDS_OF_CONTAINERS.contains(&kind))
                    }
                    Some(_) => true,
                    None => !sources.every_need_has_name,
                };
                (!fits).then_some("a need with this name that has an address")
            }
            Reference::Output(of, output) => {
                let all = self.spec.block("dependencies");
                let block = match all.then(|all| all.block(of.name)) {
                    Field::Wrong => return None,
                    Field::Absent => return Some(format!("`dependencies.{}`", of.name)),
                    Field::Given(block) => block,
                };
                if (of.name, output) == ("postgres", "directUrl") {
                    let direct = block.flag("directUrl");
                    let fits = !matches!(direct, Field::Absent | Field::Given(false));
                    (!fits).then_some("`dependencies.postgres.directUrl: true`")
                } else if let ("objectStorage", Some(bucket)) =
                    (of.name, output.strip_prefix("bucket."))
                {
                    let buckets = &sources.buckets;
                    let fits = block.list("buckets").given().is_none()
                        || buckets.contains(&Some(bucket))
                        || buckets.contains(&None);
                    (!fits).then_some(
                        "a bucket of `dependencies.objectStorage.buckets` with this name",
                    )
                } else if of.outputs.contains(&output) {
                    None
                } else {
                    return Some(format!("one of {}", of.outputs.join(", ")));
                }
            }
        };
        expected.map(str::to_owned)
    }

    fn has_address(&self) -> bool {
        self.webs > 0 || !self.complete || !self.runs_containers
    }

    /// Take note of everything that one setting refers to. The result says whether one of them is a
    /// secret. A setting among them is judged later, when all of them are read.
    fn follow(
        &mut self,
        entry: Block<'a>,
        at: usize,
        sources: &Sources<'a>,
        links: &mut Links,
    ) -> bool {
        let mut takes_secret = false;
        let from = entry.text("from").given();
        let from = from.map(|from| vec![reference_in(from, self.version)]);
        let template = entry.text("template").given();
        let template = template.map(|template| references_in(template, self.version));
        for (field, references) in [("from", from), ("template", template)] {
            let path = format!("env/{at}/{field}");
            let references = references.unwrap_or_default();
            let is_one_of_many = references.len() > 1;
            for (number, reference) in (1_u32..).zip(references) {
                let place = is_one_of_many.then_some(number);
                let Some(reference) = reference else {
                    self.report_number(Code::ReferenceSyntax, &path, [], place);
                    continue;
                };
                if let Some(expected) = self.missing(reference, sources) {
                    let params = [("expected", expected.into())];
                    self.report_number(Code::ReferenceUnresolved, &path, params, place);
                }
                let target = match reference {
                    Reference::Output(of, output) => {
                        takes_secret |=
                            SECRET_OUTPUTS.contains(&output) && of.outputs.contains(&output);
                        continue;
                    }
                    Reference::Need(name) => {
                        let need = sources.needs.get(name);
                        let kind = need.and_then(|need| need.text("type").given());
                        takes_secret |= kind.is_some_and(|kind| {
                            NEEDS_WITH_ADDRESS.contains(&kind) && kind != "app"
                        });
                        continue;
                    }
                    Reference::Setting(name) => sources.positions.get(name),
                    Reference::Address | Reference::Commit | Reference::Component(_) => continue,
                };
                let Some(&target) = target else {
                    continue;
                };
                links.uses[at].push(target);
                links.used_by[target].push(at);
                let other = self.setting_at(target).and_then(phase_of);
                if let (Some(phase), Some(other)) = (phase_of(entry), other)
                    && other != "both"
                    && other != phase
                {
                    let params = [("phase", phase.into())];
                    self.report_number(Code::PhaseMismatch, &path, params, place);
                }
            }
        }
        takes_secret
    }

    /// Report something about one of the references in a text.
    fn report_number<const N: usize>(
        &mut self,
        code: Code,
        path: &str,
        params: [(&'static str, AppParam); N],
        number: Option<u32>,
    ) {
        self.report(code, path, params);
        if let (Some(number), Some(issue)) = (number, self.issues.last_mut()) {
            issue.params.insert("number", number.into());
        }
    }

    fn setting_at(&self, at: usize) -> Option<Block<'a>> {
        let settings = self.spec.list("env").given().unwrap_or_default();
        settings.get(at).and_then(Block::of)
    }

    /// Settings that use each other in a circle, and templates that lie too deep in each other.
    fn nesting(&mut self, links: &Links) {
        let mut open: Vec<usize> = links.uses.iter().map(Vec::len).collect();
        let mut depth = vec![1; open.len()];
        let mut done: Vec<usize> = (0..open.len()).filter(|at| open[*at] == 0).collect();
        let mut next = 0;
        while let Some(&at) = done.get(next) {
            next += 1;
            // The ones above it are too deep only because this one is.
            if depth[at] == MOST_LEVELS + 1 {
                let params = [("limit", MOST_LEVELS.into())];
                self.report(Code::TemplateTooDeep, &format!("env/{at}/template"), params);
            }
            for &user in &links.used_by[at] {
                depth[user] = depth[user].max(depth[at] + 1);
                open[user] -= 1;
                if open[user] == 0 {
                    done.push(user);
                }
            }
        }
        // Every setting that is left leads into a circle.
        let follow = |at: usize| links.uses[at].iter().copied().find(|next| open[*next] > 0);
        let mut walks: Vec<Option<usize>> = vec![None; open.len()];
        for start in (0..open.len()).filter(|at| open[*at] > 0) {
            let mut walk = Vec::new();
            let mut at = start;
            while walks[at].is_none() {
                walks[at] = Some(start);
                walk.push(at);
                at = follow(at).unwrap_or(at);
            }
            if walks[at] != Some(start) {
                continue;
            }
            let mut circle: Vec<usize> = walk.into_iter().skip_while(|one| *one != at).collect();
            let lowest = circle.iter().min().copied();
            let first = circle.iter().position(|one| Some(*one) == lowest);
            circle.rotate_left(first.unwrap_or_default());
            let entries: Vec<String> = circle.iter().map(|at| format!("/spec/env/{at}")).collect();
            let params = [("entries", entries.join(", ").into())];
            let path = format!("env/{}/template", circle[0]);
            self.report(Code::TemplateCycle, &path, params);
        }
    }

    fn generated(&mut self, entry: Block<'_>, path: &str) {
        let Field::Given(validate) = entry.block("validate") else {
            return;
        };
        let generate = entry.block("generate").given();
        let made = generate.map_or(Length::Unknown, length_of);
        let limit = |field: &str| validate.whole(field).given();
        let mut conflicts = Vec::new();
        if made != Length::Unknown
            && limit("length").is_some_and(|length| made != Length::Fixed(length))
        {
            conflicts.push("length");
        }
        if let Length::Fixed(made) = made {
            if limit("minLength").is_some_and(|least| made < least) {
                conflicts.push("minLength");
            }
            if limit("maxLength").is_some_and(|most| made > most) {
                conflicts.push("maxLength");
            }
        }
        let pattern = validate.text("pattern").given();
        match pattern.map(|pattern| self.answers(pattern, generate)) {
            Some(None) => {
                let path = format!("{path}/pattern");
                self.report(Code::PatternUnsupported, &path, []);
            }
            Some(Some(answers)) if answers.contains(&false) => conflicts.push("pattern"),
            _ => {}
        }
        for field in conflicts {
            let path = format!("{path}/{field}");
            self.report(Code::GenerateValidateConflict, &path, []);
            if let (Length::Fixed(made), Some(issue)) = (made, self.issues.last_mut()) {
                issue.params.insert("generated", made.into());
            }
        }
    }

    /// Whether the pattern is found in each sample of a generated value. `None` when nobody can use it.
    fn answers(&self, pattern: &str, generate: Option<Block<'_>>) -> Option<Vec<bool>> {
        if looks_around(pattern) {
            return None;
        }
        let Some(matches) = self.facts.matches_pattern else {
            return Some(Vec::new());
        };
        let samples = generate.map(samples_of).unwrap_or_default();
        if samples.is_empty() {
            return matches(pattern, "").map(|_| Vec::new());
        }
        samples.iter().map(|text| matches(pattern, text)).collect()
    }

    /// Check where the values of the settings come from, and who uses them.
    pub(crate) fn check_settings(&mut self) {
        let spec = self.spec;
        let mut positions = BTreeMap::new();
        for (at, entry) in spec.blocks("env") {
            if let Field::Given(name) = entry.text("name") {
                positions.entry(name).or_insert(at);
            }
        }
        let storage = spec.block("dependencies");
        let storage = storage.then(|all| all.block("objectStorage"));
        let buckets = storage.then(|storage| storage.list("buckets"));
        let sources = Sources {
            positions,
            needs: by_name(spec, "needs"),
            every_need_has_name: every_has_name(spec, "needs"),
            buckets: buckets
                .given()
                .unwrap_or_default()
                .iter()
                .map(Value::as_str)
                .collect(),
        };
        let size = spec.list("env").given().unwrap_or_default().len();
        let mut links = Links {
            uses: vec![Vec::new(); size],
            used_by: vec![Vec::new(); size],
        };
        let mut secrets = Vec::new();
        for (at, entry) in spec.blocks("env") {
            if self.follow(entry, at, &sources, &mut links) || is_marked(entry) {
                secrets.push(at);
            }
        }
        let secrets = reachable(secrets, &links.used_by);
        for (at, entry) in spec.blocks("env") {
            if secrets[at] && !is_marked(entry) && entry.flag("secret") != Field::Wrong {
                let path = format!("env/{at}/secret");
                self.report(Code::SecretReferenceNotSecret, &path, []);
                if let Some(issue) = self.issues.last_mut() {
                    issue.fix = Some(AppFix {
                        path: issue.path.clone(),
                        value: true.into(),
                    });
                }
            }
            self.generated(entry, &format!("env/{at}/validate"));
        }
        self.nesting(&links);
        self.users(&sources.positions, &secrets);
    }

    /// The other places that name a setting.
    fn users(&mut self, positions: &BTreeMap<&str, usize>, secrets: &[bool]) {
        let complete = self.every_setting_has_name;
        let spec = self.spec;
        if let Field::Given(build) = spec.block("build") {
            for (at, argument) in build.blocks("args") {
                let Field::Given(name) = argument.text("fromEnv") else {
                    continue;
                };
                let path = format!("build/args/{at}/fromEnv");
                let Some(&target) = positions.get(name) else {
                    if complete {
                        let params = [("expected", ANY_SETTING.into())];
                        self.report(Code::ReferenceUnresolved, &path, params);
                    }
                    continue;
                };
                if self.setting_at(target).and_then(phase_of) == Some("runtime") {
                    self.report(Code::PhaseMismatch, &path, [("phase", "build".into())]);
                }
                if secrets[target] {
                    self.report(Code::SecretBuildArg, &path, []);
                }
            }
        }
        for list in ["jobs", "cron"] {
            for (at, entry) in spec.blocks(list) {
                let Field::Given(name) = entry.block("http").then(|http| http.text("authEnv"))
                else {
                    continue;
                };
                let reason = match positions.get(name) {
                    None => complete.then_some("unknown_name"),
                    Some(&target) => {
                        let stated = self.setting_at(target).map(|target| target.flag("secret"));
                        let is_open = !secrets[target] && stated != Some(Field::Wrong);
                        is_open.then_some("not_secret")
                    }
                };
                if let Some(reason) = reason {
                    let path = format!("{list}/{at}/http/authEnv");
                    let params = [("reason", reason.into())];
                    self.report(Code::AuthEnvNotSecret, &path, params);
                }
            }
        }
        let names = spec.block("domains");
        let names = names.then(|domains| domains.list("publicUrlEnv"));
        for (at, name) in names.given().unwrap_or_default().iter().enumerate() {
            let is_unknown = name
                .as_str()
                .is_some_and(|name| !positions.contains_key(name));
            if complete && is_unknown {
                let path = format!("domains/publicUrlEnv/{at}");
                let params = [("expected", ANY_SETTING.into())];
                self.report(Code::ReferenceUnresolved, &path, params);
            }
        }
    }
}
