// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::report::{Amount, CapabilityReport, OfferedNeed};
use ever_app_spec::{
    AppIssue, AppIssueCode as Code, AppParam, AppPlace, app_spec_version_of, compare_issues,
    issue_of, origin_of, resolve_document,
};
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::sync::LazyLock;

/// Where the resources for a need come from.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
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
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ResolvedNeed {
    /// Place of the need in the document, as a JSON Pointer.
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
    /// Why the app cannot run there. Without an issue it can.
    pub issues: Vec<AppIssue>,
    /// The first form of the app that the target runs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub form: Option<String>,
    /// The needs that are settled, in the order of the document. A need with an issue is not here.
    pub needs: Vec<ResolvedNeed>,
    /// If there are issues, the other targets without any, in the order in which they were given.
    pub fits: Vec<String>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ComparisonOptions<'a> {
    /// Name of the environment, such as `staging`.
    pub environment: Option<&'a str>,
    /// Reports of other targets.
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

/// The first engine of the app that the target has.
fn engine_of(wanted: &[&str], offered: &[String]) -> Option<String> {
    let find = |engine: &&str| match *engine {
        "any" => offered.first(),
        engine => offered.iter().find(|name| *name == engine),
    };
    wanted.iter().find_map(find).cloned()
}

/// What an app asks of a need that the target has.
fn option_problems(need: &Block, path: &str, engine: &str, offer: &OfferedNeed) -> Vec<Problem> {
    let mut found = Vec::new();
    let missing = |field: &str| problem(Code::NeedOptionMissing, format!("{path}/{field}"), []);
    let extensions = offer.extensions.as_deref().unwrap_or_default();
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
    if text(need, "consistency") == Some("strong") {
        let offered = offer.consistency.as_deref().unwrap_or_default();
        if !offered.iter().any(|name| name == "strong") {
            found.push(missing("consistency").offered(offered));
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

/// What the target does for a need, or why it cannot.
fn settle(
    need: &Need<'_>,
    report: &CapabilityReport,
    form: Option<&str>,
) -> Result<ResolvedNeed, Vec<Problem>> {
    let offer = report.needs.as_ref().and_then(|all| all.get(need.kind));
    let offer = offer.filter(|offer| offer.available == Some(true));
    let engines = offer.and_then(|offer| offer.engines.as_deref());
    let engines = engines.unwrap_or_default();
    let engine = (need.kind == "sql").then(|| engine_of(&need.engines, engines));
    let of_other_form =
        WORKER_TYPES.contains(&need.kind) && form.is_some_and(|form| form != "worker");
    let found = match (offer, &engine) {
        (_, Some(None)) => {
            vec![problem(Code::SqlEngineUnavailable, &need.engines_path, []).offered(engines)]
        }
        (None, _) => {
            let params = [("type", need.kind.into())];
            vec![problem(Code::NeedUnavailable, &need.path, params)]
        }
        (Some(_), _) if of_other_form => {
            let params = [("type", need.kind.into()), ("form", "worker".into())];
            vec![problem(Code::NeedUnavailable, &need.path, params)]
        }
        (Some(offer), engine) => {
            let engine = engine.as_ref().and_then(Option::as_deref);
            option_problems(need.block, &need.path, engine.unwrap_or("redis"), offer)
        }
    };
    let how = if found.is_empty() {
        HowResolved::New
    } else if text(need.block, "external") == Some("allowed") {
        HowResolved::External
    } else if need.block.get("optional") == Some(&Value::Bool(true)) {
        HowResolved::Off
    } else {
        return Err(found);
    };
    let is_new = how == HowResolved::New;
    Ok(ResolvedNeed {
        path: need.path.clone(),
        name: need.name.to_owned(),
        kind: need.kind.to_owned(),
        how,
        engine: engine.flatten().filter(|_| is_new),
        region: offer
            .and_then(|offer| offer.region.clone())
            .filter(|_| is_new),
    })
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

/// Components that the target cannot run beside the chosen form.
fn helper_problems(spec: &Block, forms: &[Form<'_>], offered: &[String]) -> Vec<Problem> {
    // Beside a container form the primary web component is the app itself. Everything else helps it.
    let primary = block(spec, "domains").get("primaryComponent");
    let is_app = |component: &Block| {
        text(component, "role") == Some("web")
            && (primary.is_none() || component.get("name") == primary)
    };
    let has_container = forms.iter().any(|form| form.name == Some("container"));
    let app = blocks(spec, "components").position(is_app);
    let app = app.filter(|_| has_container);
    let helpers = (0..list(spec, "components").len()).filter(|at| Some(*at) != app);
    helpers
        .map(|at| problem(Code::FormUnavailable, format!("components/{at}"), []).offered(offered))
        .collect()
}

/// Compare a document with one target.
fn judge(source: &Value, report: &CapabilityReport, environment: Option<&str>) -> Comparison {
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
    let mut problems = Vec::new();

    let forms = forms_of(spec);
    let chosen = forms.iter().find(|form| form.name.is_some_and(offers));
    let form = chosen.and_then(|form| form.name);
    match form {
        None => {
            problems.push(problem(Code::FormUnavailable, "runtime/form", []).offered(offered));
        }
        Some("container") => {}
        Some(_) if !offers("container") => problems.extend(helper_problems(spec, &forms, offered)),
        Some(_) => {}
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

    let mut needs = Vec::new();
    for need in needs_of(spec) {
        match settle(&need, report, form) {
            Ok(settled) => needs.push(ResolvedNeed {
                path: origin_of(&resolved.origins, &format!("/spec/{}", settled.path)),
                ..settled
            }),
            Err(found) => problems.extend(found),
        }
    }
    if form == Some("container")
        && needs
            .iter()
            .any(|need| need.engine.as_deref() == Some("sqlite"))
    {
        for (at, component) in blocks(spec, "components").enumerate() {
            let replicas = component.get("replicas").and_then(Value::as_f64);
            if replicas.is_some_and(|replicas| replicas > 1.0) {
                problems.push(problem(
                    Code::SqliteOneCopy,
                    format!("components/{at}/replicas"),
                    [],
                ));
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
    let mut found = judge(document, report, options.environment);
    if !found.issues.is_empty() {
        for other in options.others {
            let fits = || {
                judge(document, other, options.environment)
                    .issues
                    .is_empty()
            };
            if let Some(target) = other.target.as_ref().filter(|_| fits()) {
                found.fits.push(target.clone());
            }
        }
    }
    found
}
