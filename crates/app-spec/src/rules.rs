// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::access::AppRight;
use crate::block::{Block, Field};
use crate::issues::{AppFix, AppIssue, AppIssueCode as Code, AppIssueLevel, AppParam, issue_of};
use crate::resolve::AppPlace;
use crate::schedule::{Schedule, judge_schedule};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

type ClassOf<'a> = &'a dyn Fn(&str) -> Option<String>;
type HasDescription<'a> = &'a dyn Fn(AppRight, &str) -> bool;
type MatchesPattern<'a> = &'a dyn Fn(&str, &str) -> Option<bool>;

/// What only the caller can know. A rule whose fact is missing is left out.
#[derive(Clone, Copy, Default)]
pub struct AppFacts<'a> {
    /// Judge the document as it is for a target or an environment. Without both it is judged as it stands.
    pub place: AppPlace<'a>,
    /// Whether everybody can read the repository with the app's source code.
    pub repository_is_public: Option<bool>,
    /// Class of a licence by its SPDX expression, such as `green`. `None` when it is not known.
    pub license_class: Option<ClassOf<'a>>,
    /// Whether a text looks like a real secret.
    pub looks_secret: Option<&'a dyn Fn(&str) -> bool>,
    /// Whether an image without a digest is an error instead of a warning.
    pub require_pinned_image: bool,
    /// Whether a regular expression is found in a text, given in this order. `None` when the expression
    /// cannot be read. Use an engine that always ends in good time, because the document says what it has
    /// to look for.
    pub matches_pattern: Option<MatchesPattern<'a>>,
    /// Whether a right has a description that a person can read, so that the document needs none.
    pub has_description: Option<HasDescription<'a>>,
}

const SECRET_WORDS: [&str; 8] = [
    "SECRET",
    "TOKEN",
    "PASSWORD",
    "PASSWD",
    "PRIVATE",
    "CREDENTIAL",
    "APIKEY",
    "API_KEY",
];
const SOURCES: [&str; 5] = ["value", "from", "template", "generate", "prompt"];

/// What an amount is, and the least and largest one as they are written.
type Limits = (&'static str, &'static str, &'static str);
const CPU: Limits = ("amount of processor time", "10m", "64");
const MEMORY: Limits = ("amount of memory", "64Mi", "256Gi");
const STORAGE: Limits = ("amount of storage", "100Mi", "500Gi");
const BUILD_MEMORY: Limits = (MEMORY.0, "1Gi", "64Gi");

/// Processor time in cores, memory and storage in `MiB`.
fn amount_of(text: &str) -> Option<f64> {
    let units = [("m", 1000.0), ("Gi", 1.0 / 1024.0), ("Mi", 1.0)];
    let found = units
        .iter()
        .find_map(|(unit, parts)| Some((text.strip_suffix(unit)?, parts)));
    let (number, parts) = found.unwrap_or((text, &1.0));
    Some(number.parse::<f64>().ok()? / parts)
}

pub(crate) struct Rules<'a> {
    /// The document, with the changes for one place in it if there is one.
    pub spec: Block<'a>,
    /// What the author has written.
    pub source: Block<'a>,
    pub version: u32,
    pub facts: AppFacts<'a>,
    pub issues: Vec<AppIssue>,
    /// The first component with each name.
    pub components: BTreeMap<&'a str, Block<'a>>,
    /// Whether the name and the role of every component are known.
    pub complete: bool,
    /// The first setting with each name.
    settings: BTreeMap<&'a str, Block<'a>>,
    pub every_setting_has_name: bool,
    /// Number of components with the role `web`.
    pub webs: u32,
    pub form: Field<&'a str>,
    /// Whether the app runs as containers. A worker or static files need no components.
    pub runs_containers: bool,
}

/// Whether the name of every entry is known.
pub(crate) fn every_has_name(spec: Block<'_>, list: &str) -> bool {
    let has_name =
        |entry: &Value| Block::of(entry).is_some_and(|entry| entry.text("name").given().is_some());
    match spec.list(list) {
        Field::Absent => true,
        Field::Wrong => false,
        Field::Given(entries) => entries.iter().all(has_name),
    }
}

/// The first block with each name.
type Named<'a> = BTreeMap<&'a str, Block<'a>>;

pub(crate) fn by_name<'a>(spec: Block<'a>, list: &str) -> Named<'a> {
    let mut found = BTreeMap::new();
    for (_, entry) in spec.blocks(list) {
        if let Some(name) = entry.text("name").given() {
            found.entry(name).or_insert(entry);
        }
    }
    found
}

/// Whether an SPDX expression has a licence whose id starts with `AGPL-`.
fn names_agpl(expression: &str) -> bool {
    let ends_id = |letter: char| !letter.is_ascii_alphanumeric() && !".-".contains(letter);
    expression.split(ends_id).any(|id| {
        id.get(..5)
            .is_some_and(|start| start.eq_ignore_ascii_case("AGPL-"))
    })
}

pub(crate) fn role_of(component: Block<'_>) -> Option<&str> {
    component.text("role").given()
}

impl<'a> Rules<'a> {
    pub(crate) fn report<const N: usize>(
        &mut self,
        code: Code,
        path: &str,
        params: [(&'static str, AppParam); N],
    ) {
        self.issues
            .push(issue_of(code, &format!("/spec/{path}"), params));
    }

    fn amount(&mut self, text: Field<&str>, limits: Limits, path: &str) -> Option<f64> {
        let (what, least, most) = limits;
        let value = amount_of(text.given()?)?;
        let (bound, limit) = if value < amount_of(least)? {
            ("at least", least)
        } else if value > amount_of(most)? {
            ("at most", most)
        } else {
            return Some(value);
        };
        let params = [
            ("what", what.into()),
            ("bound", bound.into()),
            ("limit", limit.into()),
        ];
        self.report(Code::OutOfRange, path, params);
        None
    }

    fn exactly_one(&mut self, names: [&'static str; 2], entry: Block<'_>, path: &str) {
        let [first, second] = names;
        let has = entry.has(first);
        if self.version > 1 && has == entry.has(second) {
            let params = [
                ("first", first.into()),
                ("second", second.into()),
                ("found", if has { "both" } else { "neither" }.into()),
            ];
            self.report(Code::ExactlyOneOf, path, params);
        }
    }

    fn component(&mut self, entry: Block<'a>, path: &str) {
        let is_worker = role_of(entry) == Some("worker");
        let port = entry.number("port");
        if role_of(entry) == Some("web") && port.is_absent() {
            self.report(Code::WebComponentNeedsPort, &format!("{path}/port"), []);
        }
        if is_worker && port.given().is_some() {
            self.report(Code::WorkerPortForbidden, &format!("{path}/port"), []);
        }
        for name in ["startup", "readiness", "liveness"] {
            let probe = entry.block("probes").then(|probes| probes.block(name));
            if let Field::Given(probe) = probe {
                let path = format!("{path}/probes/{name}");
                self.exactly_one(["http", "tcp"], probe, &path);
                if is_worker && probe.flag("tcp").given().is_some() && port.is_absent() {
                    self.report(Code::WorkerProbeWithoutPort, &format!("{path}/tcp"), []);
                }
            }
        }
        let resources = entry.block("resources");
        let limits = [("cpu", "cpuLimit", CPU), ("memory", "memoryLimit", MEMORY)];
        for (request, limit, allowed) in limits {
            let mut read = |field: &str| {
                let text = resources.then(|resources| resources.text(field));
                self.amount(text, allowed, &format!("{path}/resources/{field}"))
            };
            if let (Some(least), Some(most)) = (read(request), read(limit))
                && most < least
            {
                let path = format!("{path}/resources/{limit}");
                let params = [("request", request.into())];
                self.report(Code::LimitBelowRequest, &path, params);
            }
        }
        for (at, volume) in entry.blocks("volumes") {
            let path = format!("{path}/volumes/{at}/size");
            self.amount(volume.text("size"), STORAGE, &path);
        }
        let volumes = entry.list("volumes").given().unwrap_or_default();
        let replicas = entry.number("replicas").given();
        if !volumes.is_empty() && replicas.is_some_and(|replicas| replicas > 1.0) {
            self.report(Code::VolumeReplicas, &format!("{path}/replicas"), []);
        }
    }

    fn build(&mut self) {
        let build = self.spec.block("build");
        let strategy = build.then(|build| build.text("strategy"));
        if self.runs_containers {
            let components = self.spec.list("components");
            let none = components.is_absent() || components == Field::Given(&[]);
            let needed = strategy.given().is_some_and(|strategy| strategy != "none");
            if none && needed {
                self.report(Code::StrategyRequiresComponents, "build/strategy", []);
            }
            if !none && components != Field::Wrong && strategy.is_absent() {
                self.report(Code::ComponentsRequireStrategy, "build/strategy", []);
            }
        }
        let Field::Given(build) = build else {
            return;
        };
        let memory = build
            .block("resources")
            .then(|resources| resources.text("memory"));
        self.amount(memory, BUILD_MEMORY, "build/resources/memory");
        let image = build.text("image").given();
        if strategy == Field::Given("image")
            && image.is_some_and(|image| !image.contains("@sha256:"))
        {
            self.report(Code::ImageNotPinned, "build/image", []);
            if let (true, Some(issue)) = (self.facts.require_pinned_image, self.issues.last_mut()) {
                issue.level = AppIssueLevel::Error;
            }
        }
        self.build_arguments(build, "build");
    }

    fn build_arguments(&mut self, build: Block<'_>, place: &str) {
        for (at, argument) in build.blocks("args") {
            let path = format!("{place}/args/{at}");
            self.exactly_one(["value", "fromEnv"], argument, &path);
            let name = argument.text("name").given().unwrap_or_default();
            let value = argument.text("value").given().unwrap_or_default();
            let told = SECRET_WORDS.iter().any(|word| name.contains(word));
            if !value.is_empty() && (told || self.looks_secret(value)) {
                self.report(Code::LiteralSecretInBuildArgs, &format!("{path}/value"), []);
            }
        }
    }

    fn looks_secret(&self, text: &str) -> bool {
        self.facts.looks_secret.is_some_and(|looks| looks(text))
    }

    fn origin(&mut self) {
        let source = self.spec.block("source");
        let relation = source.then(|source| source.text("relation"));
        let has_upstream = source
            .then(|source| source.block("upstream"))
            .given()
            .is_some();
        let pulls = self.spec.block("upstreamPullRequests");
        if relation == Field::Given("link") {
            if has_upstream {
                self.report(Code::UpstreamForbiddenForLink, "source/upstream", []);
            }
            if self.spec.block("upstreamSync").given().is_some() {
                self.report(Code::UpstreamSyncRequiresUpstream, "upstreamSync", []);
            }
        }
        let path = "upstreamPullRequests/enabled";
        let is_other = relation.given().is_some_and(|relation| relation != "fork");
        if is_other && pulls.then(|pulls| pulls.flag("enabled")) == Field::Given(true) {
            self.report(Code::UpstreamPrsRequireFork, path, []);
        }
        let path = "upstreamPullRequests/requireApproval";
        if pulls.then(|pulls| pulls.flag("requireApproval")) == Field::Given(false) {
            self.report(Code::UpstreamPrApprovalRequired, path, []);
        }

        let license = self.spec.block("license");
        let offer = license.then(|license| license.text("sourceOfferUrl"));
        let is_hidden = self.facts.repository_is_public == Some(false);
        let spdx = license.then(|license| license.text("spdx")).given();
        // A linked repository is the original itself. It owes its source code only under a licence of this
        // family.
        let asks = match relation {
            Field::Given("link") => spdx.is_some_and(names_agpl),
            Field::Given(_) | Field::Absent => true,
            Field::Wrong => false,
        };
        if is_hidden && asks && offer.is_absent() {
            self.report(Code::SourceOfferMissing, "license/sourceOfferUrl", []);
        }
        let stated = license.then(|license| license.text("class"));
        let class = spdx
            .filter(|spdx| !spdx.is_empty())
            .zip(self.facts.license_class)
            .and_then(|(spdx, class)| class(spdx));
        if let (Field::Given("green"), Some(class)) = (stated, class)
            && class != "green"
        {
            let params = [("class", class.into())];
            self.report(Code::LicenseDeclaredMismatch, "license/class", params);
        }
    }

    fn primary_component(&mut self) {
        let path = "domains/primaryComponent";
        let name = self
            .spec
            .block("domains")
            .then(|domains| domains.text("primaryComponent"));
        match name {
            Field::Absent if self.webs > 1 => {
                let params = [("count", self.webs.into())];
                self.report(Code::PrimaryComponentInvalid, path, params);
            }
            Field::Given(name) if self.complete => {
                let component = self.components.get(name).copied();
                if component.and_then(role_of) != Some("web") {
                    self.report(Code::PrimaryComponentInvalid, path, []);
                }
            }
            _ => {}
        }
    }

    /// Secrets that stand in the document itself.
    fn written(&mut self, entry: Block<'_>, is_secret: bool, path: &str) {
        let is_old = self.version == 1;
        if let Field::Given(value) = entry.text("value") {
            let is_secret = is_secret || entry.flag("secret") == Field::Given(true);
            if is_secret || !is_old && self.looks_secret(value) {
                let code = if is_old {
                    Code::LiteralSecretValue
                } else {
                    Code::SecretInDocument
                };
                self.report(code, &format!("{path}/value"), []);
            }
        }
        let example = entry.block("prompt").then(|prompt| prompt.text("example"));
        let example = example.given().unwrap_or_default();
        if !example.is_empty() && self.looks_secret(example) {
            let path = format!("{path}/prompt/example");
            self.report(Code::PromptExampleSecret, &path, []);
        }
    }

    fn setting(&mut self, entry: Block<'a>, path: &str) {
        let found: Vec<&str> = SOURCES
            .into_iter()
            .filter(|source| entry.has(source))
            .collect();
        if found.len() != 1 {
            let params = [("allowed", SOURCES.join(", ").into())];
            self.report(Code::EnvSourceCount, path, params);
            if let (false, Some(issue)) = (found.is_empty(), self.issues.last_mut()) {
                issue.params.insert("found", found.join(", ").into());
            }
        }
        self.written(entry, false, path);
        if entry.flag("secret") == Field::Given(false) && entry.has("generate") {
            self.report(Code::GeneratedNotSecret, &format!("{path}/secret"), []);
        }
        let generate = entry.block("generate");
        if generate.then(|generate| generate.text("kind")) == Field::Given("keypair")
            && let Field::Given(pair) = generate.then(|generate| generate.block("keypair"))
        {
            let name = entry.text("name").given().unwrap_or_default();
            self.keypair(name, pair, &format!("{path}/generate/keypair"));
        }
    }

    fn keypair(&mut self, name: &str, pair: Block<'a>, path: &str) {
        let (format, password) = (pair.text("format"), pair.text("passwordEnv"));
        let kind = pair.text("type").given();
        if format == Field::Given("base64url-raw")
            && kind.is_some_and(|kind| !["ed25519", "ec-p256"].contains(&kind))
        {
            self.report(
                Code::KeypairFormatUnsupported,
                &format!("{path}/format"),
                [],
            );
        }
        let wrong = match (format, password) {
            (Field::Wrong, _) | (_, Field::Wrong) => None,
            (Field::Given("pkcs12"), Field::Absent) => Some("missing"),
            (Field::Given("pkcs12"), Field::Given(other)) if other == name => Some("itself"),
            (Field::Given("pkcs12"), Field::Given(other)) => match self.settings.get(other) {
                Some(password) => fault_of_password(*password),
                None => self.every_setting_has_name.then_some("unknown_name"),
            },
            (_, Field::Given(_)) => Some("other_format"),
            (_, Field::Absent) => None,
        };
        if let Some(reason) = wrong {
            let path = format!("{path}/passwordEnv");
            let params = [("reason", reason.into())];
            self.report(Code::KeypairPasswordInvalid, &path, params);
        }
    }

    fn call(&mut self, entry: Block<'_>, path: &str, is_smoke: bool) {
        let place = format!("{path}/component");
        let has_http = entry.block("http").given().is_some();
        let expected = if is_smoke {
            "a component with the role `web`"
        } else {
            "a component"
        };
        match entry.text("component") {
            Field::Given(name) => {
                let component = self.components.get(name).copied();
                let is_worker = component.and_then(role_of) == Some("worker");
                if component.is_none() && self.complete || is_worker && is_smoke {
                    let params = [("expected", expected.into())];
                    self.report(Code::ComponentRefUnknown, &place, params);
                } else if is_worker && has_http {
                    self.report(Code::HttpJobRequiresWebComponent, &place, []);
                }
            }
            Field::Absent
                if has_http
                    && !is_smoke
                    && self.runs_containers
                    && self.complete
                    && self.webs == 0 =>
            {
                self.report(Code::HttpJobRequiresWebComponent, &place, []);
            }
            _ => {}
        }
    }

    /// Entries of a change whose names the document does not have.
    fn known(&mut self, own: Option<&Named<'a>>, what: &'static str, block: Block<'a>, path: &str) {
        let list = path.rsplit('/').next().unwrap_or_default();
        for (at, entry) in block.blocks(list) {
            if let (Field::Given(name), Some(own)) = (entry.text("name"), own)
                && !own.contains_key(name)
            {
                let params = [("what", what.into())];
                self.report(
                    Code::OverrideUnknownName,
                    &format!("{path}/{at}/name"),
                    params,
                );
            }
        }
    }

    /// What is wrong in the changes themselves, wherever the app runs.
    fn overrides(&mut self) {
        self.widths();
        let source = self.source;
        let names_of = |list| every_has_name(source, list).then(|| by_name(source, list));
        let [needs, parts, schedules] = ["needs", "components", "cron"].map(names_of);
        let secrets = source.blocks("env").filter(|(_, entry)| {
            entry.flag("secret") == Field::Given(true) || entry.has("generate")
        });
        let secrets: BTreeSet<&str> = secrets
            .filter_map(|(_, entry)| entry.text("name").given())
            .collect();
        for (name, environment) in source.members("environments") {
            let path = format!("environments/{name}");
            for (at, entry) in environment.blocks("env") {
                let name = entry.text("name").given();
                let is_secret = name.is_some_and(|name| secrets.contains(name));
                self.written(entry, is_secret, &format!("{path}/env/{at}"));
                if is_secret && entry.flag("secret") == Field::Given(false) {
                    let place = format!("{path}/env/{at}/secret");
                    self.report(Code::EnvironmentShowsSecret, &place, []);
                    if let Some(issue) = self.issues.last_mut() {
                        issue.fix = Some(AppFix {
                            path: issue.path.clone(),
                            value: true.into(),
                        });
                    }
                }
            }
            let place = format!("{path}/components");
            self.known(parts.as_ref(), "component", environment, &place);
            let place = format!("{path}/cron");
            self.known(schedules.as_ref(), "schedule", environment, &place);
        }
        for (name, target) in source.members("targets") {
            let path = format!("targets/{name}");
            if let Field::Given(build) = target.block("build") {
                self.build_arguments(build, &format!("{path}/build"));
            }
            let place = format!("{path}/components");
            self.known(parts.as_ref(), "component", target, &place);
            let place = format!("{path}/needs");
            self.known(needs.as_ref(), "need", target, &place);
            for (at, change) in target.blocks("needs") {
                let name = change.text("name").given();
                let need = name
                    .zip(needs.as_ref())
                    .and_then(|(name, all)| all.get(name));
                let kind = need.and_then(|need| need.text("type").given());
                if kind.is_some_and(|kind| kind != "sql") && change.has("engines") {
                    let params = [("name", "engines".into())];
                    self.report(Code::UnknownField, &format!("{place}/{at}/engines"), params);
                }
            }
        }
    }

    fn lists(&mut self) {
        for (at, entry) in self.spec.blocks("env") {
            self.setting(entry, &format!("env/{at}"));
        }
        self.check_settings();
        for list in ["jobs", "cron", "smoke"] {
            for (at, entry) in self.spec.blocks(list) {
                let path = format!("{list}/{at}");
                self.call(entry, &path, list == "smoke");
                if list != "smoke" {
                    self.exactly_one(["command", "http"], entry, &path);
                }
            }
        }
        for (at, check) in self.spec.blocks("checks") {
            if check.flag("required") == Field::Given(false) {
                self.report(Code::AdvisoryCheck, &format!("checks/{at}/required"), []);
            }
        }
    }

    fn schedules(&mut self) {
        for (at, entry) in self.spec.blocks("cron") {
            let schedule = entry.text("schedule").given().map(judge_schedule);
            if schedule == Some(Schedule::Invalid) {
                self.report(Code::CronInvalid, &format!("cron/{at}/schedule"), []);
            }
        }
        let sync = self.spec.block("upstreamSync");
        let sync = sync.then(|sync| sync.text("schedule")).given();
        let code = match sync.map(judge_schedule) {
            Some(Schedule::Invalid) => Code::CronInvalid,
            Some(Schedule::Frequent) => Code::ScheduleTooFrequent,
            Some(Schedule::Hourly) | None => return,
        };
        self.report(code, "upstreamSync/schedule", []);
    }

    fn buckets(&mut self) {
        let storage = self.spec.block("dependencies");
        let storage = storage.then(|all| all.block("objectStorage"));
        let buckets = storage.then(|storage| storage.list("buckets"));
        let public = storage.then(|storage| storage.list("publicBuckets"));
        let (Field::Given(buckets), Field::Given(public)) = (buckets, public) else {
            return;
        };
        let declared: BTreeSet<&str> = buckets.iter().filter_map(Value::as_str).collect();
        if buckets.contains(&Value::Null) {
            return;
        }
        for (at, bucket) in public.iter().enumerate() {
            if bucket.as_str().is_some_and(|name| !declared.contains(name)) {
                let path = format!("dependencies/objectStorage/publicBuckets/{at}");
                self.report(Code::PublicBucketUndeclared, &path, []);
            }
        }
    }
}

/// What is wrong with the setting that has the password of a pair of keys.
fn fault_of_password(password: Block<'_>) -> Option<&'static str> {
    match password.block("generate") {
        Field::Absent => match password.flag("secret") {
            Field::Wrong => None,
            Field::Given(true) => Some("not_generated"),
            Field::Absent | Field::Given(false) => Some("not_secret"),
        },
        Field::Wrong => None,
        Field::Given(made) => {
            let kind = made.text("kind").given()?;
            (!["base64", "hex", "chars"].contains(&kind)).then_some("not_generated")
        }
    }
}

/// Check the rules between the fields of an app. `spec` may have the changes for one place in it,
/// `source` is what the author has written. The issues are not sorted.
pub(crate) fn check_rules<'a>(
    spec: Block<'a>,
    source: Block<'a>,
    version: u32,
    facts: AppFacts<'a>,
) -> Vec<AppIssue> {
    let every_has_role = spec
        .blocks("components")
        .all(|(_, entry)| role_of(entry).is_some());
    let webs = spec.blocks("components");
    let webs = webs
        .filter(|(_, entry)| role_of(*entry) == Some("web"))
        .count();
    let form = spec.block("runtime").then(|runtime| runtime.text("form"));
    let mut rules = Rules {
        spec,
        source,
        version,
        facts,
        issues: Vec::new(),
        components: by_name(spec, "components"),
        complete: every_has_name(spec, "components") && every_has_role,
        webs: u32::try_from(webs).unwrap_or(u32::MAX),
        settings: by_name(spec, "env"),
        every_setting_has_name: every_has_name(spec, "env"),
        form,
        runs_containers: matches!(form, Field::Absent | Field::Given("container")),
    };
    rules.overrides();
    for (at, entry) in spec.blocks("components") {
        rules.component(entry, &format!("components/{at}"));
    }
    rules.build();
    rules.origin();
    rules.primary_component();
    rules.names();
    rules.forms();
    rules.access();
    rules.lists();
    rules.schedules();
    rules.buckets();
    rules.issues
}
