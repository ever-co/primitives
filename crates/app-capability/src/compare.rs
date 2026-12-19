// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::report::{Amount, CapabilityReport, OfferedNeed};
use ever_app_spec::{
    AppIssue, AppIssueCode as Code, AppIssueLevel, AppParam, AppPlace, app_spec_version_of,
    compare_issues, issue_of, origin_of, resolve_document,
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::sync::LazyLock;

/// Where the resources for a need come from.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum HowResolved {
    /// The target makes it.
    New,
    /// The target does not have it, and the person gives the address of an own one.
    External,
    /// The target does not have it, and the app works without it.
    Off,
}

/// What a target does for one need of the app.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ResolvedNeed {
    /// Place of the need in the document, as a JSON Pointer.
    #[serde(default)]
    pub path: String,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub how: HowResolved,
    /// The engine of a database that the target makes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub engine: Option<String>,
    /// Whether the data stays in the region, if the report says it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Comparison {
    /// What is in the way. Without an issue of the level `error` the app can run there.
    pub issues: Vec<AppIssue>,
    /// The first form of the app that the target runs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub form: Option<String>,
    /// The needs that are settled, in the order of the document. A need with an issue is not here.
    pub needs: Vec<ResolvedNeed>,
    /// If the app cannot run there, the other targets where it can, in the order in which they were given.
    pub fits: Vec<String>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ComparisonOptions<'a> {
    /// Name of the environment, such as `staging`.
    pub environment: Option<&'a str>,
    /// What the app has for its needs, if it is installed on this target: the `needs` of an earlier comparison.
    /// Their `path` and `region` do not count. The app keeps what it has, or there is an issue. Without this a
    /// later comparison may choose another engine, and the data would stay behind.
    pub settled: &'a [ResolvedNeed],
    /// Reports of other targets. There everything is new.
    pub others: &'a [CapabilityReport],
}

type Block = Map<String, Value>;

/// Types of needs that a target has to offer. An `app` and the hosts of `outbound` are only addresses.
const OFFERED_TYPES: [&str; 11] = [
    "sql", "files", "keyValue", "queue", "state", "cache", "vectors", "browser", "steps", "images",
    "metrics",
];
/// Types that live inside a worker.
const WORKER_TYPES: [&str; 2] = ["state", "steps"];
/// The needs that the short form `dependencies` stands for.
const SHORT: [(&str, &str); 3] = [
    ("postgres", "sql"),
    ("redis", "cache"),
    ("objectStorage", "files"),
];

static NOTHING: LazyLock<Block> = LazyLock::new(Map::new);

fn block<'a>(block: &'a Block, name: &str) -> &'a Block {
    let found = block.get(name).and_then(Value::as_object);
    found.unwrap_or(&NOTHING)
}

fn list<'a>(block: &'a Block, name: &str) -> &'a [Value] {
    block
        .get(name)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn blocks<'a>(block: &'a Block, name: &str) -> impl Iterator<Item = &'a Block> {
    list(block, name)
        .iter()
        .map(|entry| entry.as_object().unwrap_or(&NOTHING))
}

fn text<'a>(block: &'a Block, name: &str) -> Option<&'a str> {
    block.get(name).and_then(Value::as_str)
}

/// One finding before its place in the document is known.
struct Problem {
    code: Code,
    path: String,
    params: BTreeMap<&'static str, AppParam>,
}

fn problem<const N: usize>(
    code: Code,
    path: impl Into<String>,
    params: [(&'static str, AppParam); N],
) -> Problem {
    Problem {
        code,
        path: path.into(),
        params: params.into(),
    }
}

impl Problem {
    /// Say what the target offers, if it offers anything.
    fn offered(mut self, names: &[String]) -> Self {
        if !names.is_empty() {
            self.params.insert("offered", names.join(", ").into());
        }
        self
    }
}

/// An amount as an issue shows it.
fn whole(amount: f64) -> AppParam {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a cast of a float ends at the limits of the type"
    )]
    let amount = amount as u32;
    amount.into()
}

fn limit_problem(
    limit: &'static str,
    path: String,
    wanted: Option<f64>,
    offered: Option<&Amount>,
) -> Option<Problem> {
    let (wanted, offered) = (wanted?, offered?.get());
    (wanted > offered).then(|| {
        let params = [
            ("limit", limit.into()),
            ("wanted", whole(wanted.ceil())),
            ("offered", whole(offered.floor())),
        ];
        problem(Code::LimitAboveTarget, path, params)
    })
}

/// Memory in `MiB`.
fn memory_of(text: &str) -> Option<f64> {
    let units = [("Mi", 1.0), ("Gi", 1024.0)];
    let found = units
        .iter()
        .find_map(|(unit, size)| Some((text.strip_suffix(unit)?, size)));
    let (number, size) = found?;
    let is_number = !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit());
    Some(number.parse::<f64>().ok().filter(|_| is_number)? * size)
}

/// Whether a version such as `17.2` is at least the wanted one. A part that is not there is 0.
fn is_at_least(version: &str, wanted: &str) -> bool {
    let is_number = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    if !version.split('.').all(is_number) || !wanted.split('.').all(is_number) {
        return false;
    }
    let mut have = version.split('.');
    for part in wanted.split('.') {
        let part = part.trim_start_matches('0');
        let other = have.next().unwrap_or_default().trim_start_matches('0');
        let order = other.len().cmp(&part.len()).then(other.cmp(part));
        if order.is_ne() {
            return order.is_gt();
        }
    }
    true
}

/// The engines of the app that the target has, in the order of the app.
fn engines_of<'a>(wanted: &[&str], offered: &'a [String]) -> Vec<&'a str> {
    let mut found = Vec::new();
    for engine in wanted {
        for name in offered.iter().map(String::as_str) {
            if (*engine == "any" || name == *engine) && !found.contains(&name) {
                found.push(name);
            }
        }
    }
    found
}

/// What an app asks of a need that the target has.
fn option_problems(need: &Block, path: &str, engine: &str, offer: &OfferedNeed) -> Vec<Problem> {
    let mut found = Vec::new();
    let missing = |field: &str| problem(Code::NeedOptionMissing, format!("{path}/{field}"), []);
    let extensions = offer.extensions.as_ref().and_then(|all| all.get(engine));
    let extensions = extensions.map(Vec::as_slice).unwrap_or_default();
    for (at, extension) in list(need, "extensions").iter().enumerate() {
        if !extensions.iter().any(|name| extension == name) {
            found.push(missing(&format!("extensions/{at}")));
        }
    }
    if let Some(version) = text(need, "version") {
        let offered = offer.versions.as_ref().and_then(|all| all.get(engine));
        if !offered.is_some_and(|offered| is_at_least(offered, version)) {
            found.push(missing("version").offered(offered.map_or(&[], std::slice::from_ref)));
        }
    }
    // `eventual` and `false` ask for nothing, so every target has them.
    let options = offer.options.as_ref();
    let consistency = options.and_then(|options| options.consistency.as_deref());
    let metric = options.and_then(|options| options.metric.as_deref());
    for (name, offered) in [("consistency", consistency), ("metric", metric)] {
        let offered = offered.unwrap_or_default();
        let asks = |wanted: &&str| (name, *wanted) != ("consistency", "eventual");
        let wanted = text(need, name).filter(asks);
        if wanted.is_some_and(|wanted| !offered.iter().any(|name| name == wanted)) {
            found.push(missing(name).offered(offered));
        }
    }
    let dead_letter = options.and_then(|options| options.dead_letter.as_deref());
    let public = options.and_then(|options| options.public.as_deref());
    for (name, offered) in [("deadLetter", dead_letter), ("public", public)] {
        let offered = offered.unwrap_or_default();
        if need.get(name) == Some(&Value::Bool(true)) && !offered.contains(&true) {
            let offered: Vec<String> = offered.iter().map(bool::to_string).collect();
            found.push(missing(name).offered(&offered));
        }
    }
    for name in ["maxObjectMb", "maxRetries", "dimensions"] {
        let wanted = need.get(name).and_then(Value::as_f64);
        let offered = offer.limits.as_ref().and_then(|limits| limits.get(name));
        found.extend(limit_problem(
            name,
            format!("{path}/{name}"),
            wanted,
            offered,
        ));
    }
    found
}

/// A need as it stands in the document.
struct Need<'a> {
    block: &'a Block,
    name: &'a str,
    kind: &'a str,
    path: String,
    engines: Vec<&'a str>,
    /// Where the engines stand.
    engines_path: String,
}

fn needs_of(spec: &Block) -> Vec<Need<'_>> {
    let mut found = Vec::new();
    for (name, kind) in SHORT {
        let dependencies = block(spec, "dependencies");
        if let Some(block) = dependencies.get(name).and_then(Value::as_object) {
            let path = format!("dependencies/{name}");
            found.push(Need {
                block,
                name,
                kind,
                engines: vec![name],
                engines_path: path.clone(),
                path,
            });
        }
    }
    for (at, block) in blocks(spec, "needs").enumerate() {
        if let (Some(name), Some(kind)) = (text(block, "name"), text(block, "type"))
            && OFFERED_TYPES.contains(&kind)
        {
            let engines = list(block, "engines").iter().filter_map(Value::as_str);
            found.push(Need {
                block,
                name,
                kind,
                path: format!("needs/{at}"),
                engines: engines.collect(),
                engines_path: format!("needs/{at}/engines"),
            });
        }
    }
    found
}

/// The engine of a database and what is in its way. `kept` is the one that has the data of the app.
fn choose_engine(
    need: &Need<'_>,
    offer: Option<&OfferedNeed>,
    kept: Option<&str>,
    copies: &[usize],
) -> (Option<String>, Vec<Problem>) {
    let offered = offer.and_then(|offer| offer.engines.as_deref());
    let offered = offered.unwrap_or_default();
    let engines = engines_of(&need.engines, offered).into_iter();
    let engines = engines.filter(|engine| kept.is_none_or(|kept| *engine == kept));
    let mut first = None;
    for engine in engines {
        let fit = offer.map(|offer| option_problems(need.block, &need.path, engine, offer));
        let mut found = fit.unwrap_or_default();
        if engine == "sqlite" {
            // Two copies of the app cannot share one file.
            found.extend(copies.iter().map(|at| {
                let path = format!("components/{at}/replicas");
                problem(Code::SqliteOneCopy, path, [])
            }));
        }
        if found.is_empty() {
            return (Some(engine.to_owned()), found);
        }
        first.get_or_insert((Some(engine.to_owned()), found));
    }
    first.unwrap_or_else(|| {
        let path = need.engines_path.as_str();
        let found = match kept {
            None => problem(Code::SqlEngineUnavailable, path, []).offered(offered),
            Some(kept) => {
                let params = [("engine", kept.into())];
                problem(Code::SettledEngineUnavailable, path, params)
            }
        };
        (None, vec![found])
    })
}

/// What the target does for a need, or why it cannot.
fn settle(
    need: &Need<'_>,
    report: &CapabilityReport,
    form: Option<&str>,
    settled: &[ResolvedNeed],
    copies: &[usize],
) -> Result<ResolvedNeed, Vec<Problem>> {
    let before = settled
        .iter()
        .find(|entry| entry.name == need.name && entry.kind == need.kind);
    let how_before = before.map(|entry| entry.how);
    let may_be_external = text(need.block, "external") == Some("allowed");
    let may_be_off = need.block.get("optional") == Some(&Value::Bool(true));
    let resolved = |how| ResolvedNeed {
        path: need.path.clone(),
        name: need.name.to_owned(),
        kind: need.kind.to_owned(),
        how,
        engine: None,
        region: None,
    };
    match how_before {
        Some(how @ HowResolved::External) if may_be_external => return Ok(resolved(how)),
        Some(how @ HowResolved::Off) if may_be_off => return Ok(resolved(how)),
        _ => {}
    }
    let offer = report.needs.as_ref().and_then(|all| all.get(need.kind));
    let offer = offer.filter(|offer| offer.available == Some(true));
    let of_other_form =
        WORKER_TYPES.contains(&need.kind) && form.is_some_and(|form| form != "worker");
    let is_settled = how_before == Some(HowResolved::New);
    let (engine, found) = match offer {
        offer if need.kind == "sql" => {
            let kept = before.filter(|_| is_settled);
            let kept = kept.and_then(|entry| entry.engine.as_deref());
            choose_engine(need, offer, kept, copies)
        }
        None => {
            let params = [("type", need.kind.into())];
            let found = problem(Code::NeedUnavailable, &need.path, params);
            (None, vec![found])
        }
        Some(_) if of_other_form => {
            let params = [("type", need.kind.into()), ("form", "worker".into())];
            let found = problem(Code::NeedUnavailable, &need.path, params);
            (None, vec![found])
        }
        Some(offer) => {
            let found = option_problems(need.block, &need.path, "redis", offer);
            (None, found)
        }
    };
    if found.is_empty() {
        return Ok(ResolvedNeed {
            engine,
            region: offer.and_then(|offer| offer.region.clone()),
            ..resolved(HowResolved::New)
        });
    }
    // What the target made has the data of the app, so nothing else takes its place.
    if may_be_external && !is_settled {
        Ok(resolved(HowResolved::External))
    } else if may_be_off && !is_settled {
        Ok(resolved(HowResolved::Off))
    } else {
        Err(found)
    }
}

/// One form of the app.
struct Form<'a> {
    name: Option<&'a str>,
    block: &'a Block,
    path: String,
}

fn forms_of(spec: &Block) -> Vec<Form<'_>> {
    let runtime = block(spec, "runtime");
    let name = match runtime.get("form") {
        None => Some("container"),
        Some(form) => form.as_str(),
    };
    let mut found = vec![Form {
        name,
        block: runtime,
        path: "runtime".to_owned(),
    }];
    for (at, block) in blocks(runtime, "alternatives").enumerate() {
        found.push(Form {
            name: text(block, "form"),
            block,
            path: format!("runtime/alternatives/{at}"),
        });
    }
    found
}

/// Components that run beside the app itself.
fn helper_problems(spec: &Block, forms: &[Form<'_>]) -> Vec<Problem> {
    // In the form `container` the primary web component is the app itself. Everything else helps it.
    let primary = block(spec, "domains").get("primaryComponent");
    let is_app = |component: &Block| {
        text(component, "role") == Some("web")
            && (primary.is_none() || component.get("name") == primary)
    };
    let has_container = forms.iter().any(|form| form.name == Some("container"));
    let app = blocks(spec, "components").position(is_app);
    let app = app.filter(|_| has_container);
    let helpers = (0..list(spec, "components").len()).filter(|at| Some(*at) != app);
    let to_problem = |at| {
        let params = [("what", "container beside the app".into())];
        problem(Code::FormUnavailable, format!("components/{at}"), params)
    };
    helpers.map(to_problem).collect()
}

/// Compare a document with one target.
fn judge(
    source: &Value,
    report: &CapabilityReport,
    environment: Option<&str>,
    settled: &[ResolvedNeed],
) -> Comparison {
    let kind = report.kind.as_str();
    let spec = source.get("spec").and_then(Value::as_object);
    let targets = block(spec.unwrap_or(&NOTHING), "targets");
    if !kind.starts_with("x-")
        && block(targets, kind).get("supported") == Some(&Value::Bool(false))
        && app_spec_version_of(source) != Some(1)
    {
        let step = kind.replace('~', "~0").replace('/', "~1");
        let path = format!("/spec/targets/{step}/supported");
        return Comparison {
            issues: vec![issue_of(Code::TargetExcluded, &path, [])],
            ..Comparison::default()
        };
    }
    let place = AppPlace {
        target: Some(kind),
        environment,
    };
    let resolved = resolve_document(source, place);
    let spec = resolved.document.get("spec").and_then(Value::as_object);
    let spec = spec.unwrap_or(&NOTHING);
    let plan = report.plan.as_ref();
    let offered = report.forms.as_deref().unwrap_or_default();
    let offers = |form: &str| offered.iter().any(|name| name == form);
    let helpers = report.helpers.as_deref().unwrap_or_default();
    let mut problems = Vec::new();

    let forms = forms_of(spec);
    let chosen = forms.iter().find(|form| form.name.is_some_and(offers));
    let form = chosen.and_then(|form| form.name);
    match form {
        None => {
            let params = [("what", "form".into())];
            problems.push(problem(Code::FormUnavailable, "runtime/form", params).offered(offered));
        }
        Some(form) if helpers.iter().any(|name| name == form) => {}
        Some(_) => problems.extend(helper_problems(spec, &forms)),
    }
    if let Some(worker) = chosen.filter(|_| form == Some("worker")) {
        let limits = block(block(worker.block, "worker"), "limits");
        let path = |name: &str| format!("{}/worker/limits/{name}", worker.path);
        let cpu = limits.get("cpuMs").and_then(Value::as_f64);
        let offered = plan.and_then(|plan| plan.cpu_ms.as_ref());
        problems.extend(limit_problem("cpuMs", path("cpuMs"), cpu, offered));
        let memory = text(limits, "memory").and_then(memory_of);
        let offered = plan.and_then(|plan| plan.memory_mb.as_ref());
        problems.extend(limit_problem("memoryMb", path("memory"), memory, offered));
    }
    let schedules =
        blocks(spec, "cron").filter(|entry| entry.get("enabled") != Some(&Value::Bool(false)));
    let schedules = u32::try_from(schedules.count()).unwrap_or(u32::MAX);
    let allowed = plan.and_then(|plan| plan.schedules.as_ref());
    problems.extend(limit_problem(
        "schedules",
        "cron".to_owned(),
        Some(schedules.into()),
        allowed,
    ));
    if text(block(block(spec, "access"), "signIn"), "mode") == Some("headers")
        && (report.private_network != Some(true) || kind == "local")
    {
        problems.push(problem(
            Code::SignInModeUnavailable,
            "access/signIn/mode",
            [],
        ));
    }

    let mail = block(spec, "mail");
    let services = report.services.as_ref();
    let mut needs_service =
        |is_wanted: bool, offered: Option<bool>, path: &str, what: &'static str| {
            if is_wanted && offered != Some(true) {
                let params = [("what", what.into())];
                problems.push(problem(Code::ServiceUnavailable, path, params));
            }
        };
    let sends = mail.get("sends") == Some(&Value::Bool(true));
    let receives = mail.get("receives").is_some_and(Value::is_object);
    let can_send = services.and_then(|services| services.mail);
    let can_get = services.and_then(|services| services.mail_in);
    needs_service(sends, can_send, "mail/sends", "send mail");
    needs_service(receives, can_get, "mail/receives", "get mail");

    let is_many = |component: &Block| {
        let replicas = component.get("replicas").and_then(Value::as_f64);
        replicas.is_some_and(|replicas| replicas > 1.0)
    };
    let components = blocks(spec, "components").enumerate();
    let copies =
        components.filter(|(_, component)| form == Some("container") && is_many(component));
    let copies: Vec<usize> = copies.map(|(at, _)| at).collect();

    let mut needs = Vec::new();
    for need in needs_of(spec) {
        match settle(&need, report, form, settled, &copies) {
            Ok(found) => needs.push(ResolvedNeed {
                path: origin_of(&resolved.origins, &format!("/spec/{}", found.path)),
                ..found
            }),
            Err(found) => {
                for found in found {
                    // Two databases can find the same component.
                    let is_same =
                        |known: &Problem| known.code == found.code && known.path == found.path;
                    if !problems.iter().any(is_same) {
                        problems.push(found);
                    }
                }
            }
        }
    }
    let to_issue = |problem: Problem| {
        let path = origin_of(&resolved.origins, &format!("/spec/{}", problem.path));
        let mut issue = issue_of(problem.code, &path, []);
        issue.params = problem.params;
        issue
    };
    let mut issues: Vec<AppIssue> = problems.into_iter().map(to_issue).collect();
    issues.sort_by(compare_issues);
    Comparison {
        issues,
        form: form.map(str::to_owned),
        needs,
        fits: Vec::new(),
    }
}

fn is_refused(found: &Comparison) -> bool {
    let mut issues = found.issues.iter();
    issues.any(|issue| issue.level == AppIssueLevel::Error)
}

/// Whether an app can run on a target, and what the target does for each of its needs. Pure and without
/// I/O: the same document and the same reports give the same answer.
///
/// Check the document first, also for this target and environment. This function does not look for mistakes
/// in it, and reads what is wrong as if it were not there.
#[must_use]
pub fn compare_with_target(
    document: &Value,
    report: &CapabilityReport,
    options: ComparisonOptions<'_>,
) -> Comparison {
    let mut found = judge(document, report, options.environment, options.settled);
    if is_refused(&found) {
        for other in options.others {
            let fits = || !is_refused(&judge(document, other, options.environment, &[]));
            if let Some(target) = other.target.as_ref().filter(|_| fits()) {
                found.fits.push(target.clone());
            }
        }
    }
    found
}
