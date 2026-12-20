// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fmt::{self, Write as _};
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AppIssueLevel {
    Error,
    Warning,
    Info,
}

macro_rules! codes {
    ($($name:ident = $text:literal,)*) => {
        #[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
        pub enum AppIssueCode {
            $(#[serde(rename = $text)] $name,)*
        }

        impl AppIssueCode {
            /// The stable text of the code.
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$name => $text,)*
                }
            }
        }
    };
}

codes! {
    Required = "required",
    InvalidType = "invalid_type",
    InvalidEnum = "invalid_enum",
    OutOfRange = "out_of_range",
    Pattern = "pattern",
    PathOutsideRepository = "path_outside_repository",
    UnknownField = "unknown_field",
    UnknownFieldNewerVersion = "unknown_field_newer_version",
    OverrideNotAllowed = "override_not_allowed",
    NeedsSpecVersion2 = "needs_spec_version_2",
    NewerVersionNotEffective = "newer_version_not_effective",
    WebComponentNeedsPort = "web_component_needs_port",
    WorkerPortForbidden = "worker_port_forbidden",
    WorkerProbeWithoutPort = "worker_probe_without_port",
    StrategyRequiresComponents = "strategy_requires_components",
    ComponentsRequireStrategy = "components_require_strategy",
    PrimaryComponentInvalid = "primary_component_invalid",
    DuplicateName = "duplicate_name",
    EnvSourceCount = "env_source_count",
    LiteralSecretValue = "literal_secret_value",
    GeneratedNotSecret = "generated_not_secret",
    LiteralSecretInBuildArgs = "literal_secret_in_build_args",
    PromptExampleSecret = "prompt_example_secret",
    UpstreamPrApprovalRequired = "upstream_pr_approval_required",
    UpstreamForbiddenForLink = "upstream_forbidden_for_link",
    UpstreamSyncRequiresUpstream = "upstream_sync_requires_upstream",
    UpstreamPrsRequireFork = "upstream_prs_require_fork",
    ComponentRefUnknown = "component_ref_unknown",
    HttpJobRequiresWebComponent = "http_job_requires_web_component",
    LimitBelowRequest = "limit_below_request",
    VolumeReplicas = "volume_replicas",
    ImageNotPinned = "image_not_pinned",
    AdvisoryCheck = "advisory_check",
    ScheduleTooFrequent = "schedule_too_frequent",
    CronInvalid = "cron_invalid",
    ReservedEnvName = "reserved_env_name",
    LicenseDeclaredMismatch = "license_declared_mismatch",
    KeypairFormatUnsupported = "keypair_format_unsupported",
    KeypairPasswordInvalid = "keypair_password_invalid",
    SourceOfferMissing = "sourceOfferMissing",
    PublicBucketUndeclared = "public_bucket_undeclared",
    BlueprintRepoOutsideOrg = "blueprint_repo_outside_org",
    ExactlyOneOf = "exactly_one_of",
    ReferenceSyntax = "reference_syntax",
    ReferenceUnresolved = "reference_unresolved",
    SecretReferenceNotSecret = "secret_reference_not_secret",
    PhaseMismatch = "phase_mismatch",
    TemplateCycle = "template_cycle",
    TemplateTooDeep = "template_too_deep",
    GenerateValidateConflict = "generate_validate_conflict",
    PatternUnsupported = "pattern_unsupported",
    SecretBuildArg = "secret_build_arg",
    AuthEnvNotSecret = "auth_env_not_secret",
    FormForbidsField = "form_forbids_field",
    PublicRouteTooWide = "public_route_too_wide",
    PublicAccessProposed = "public_access_proposed",
    PurposeMissing = "purpose_missing",
    SecretInDocument = "secret_in_document",
    ReservedName = "reserved_name",
    NeedDeclaredTwice = "need_declared_twice",
    EnvironmentWiderAccess = "environment_wider_access",
    CategoryUnknown = "category_unknown",
    OverrideUnknownName = "override_unknown_name",
    EnvironmentShowsSecret = "environment_shows_secret",
    TargetExcluded = "target_excluded",
    FormUnavailable = "form_unavailable",
    SqlEngineUnavailable = "sql_engine_unavailable",
    SettledEngineUnavailable = "settled_engine_unavailable",
    NeedUnavailable = "need_unavailable",
    NeedOptionMissing = "need_option_missing",
    SqliteOneCopy = "sqlite_one_copy",
    SignInModeUnavailable = "sign_in_mode_unavailable",
    LimitAboveTarget = "limit_above_target",
    ServiceUnavailable = "service_unavailable",
    RightsWaiting = "rights_waiting",
    PreviewRightsWithheld = "preview_rights_withheld",
    FileTooLarge = "file_too_large",
    YamlSyntax = "yaml_syntax",
    DuplicateKey = "duplicate_key",
    YamlAliasLimit = "yaml_alias_limit",
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(untagged)]
pub enum AppParam {
    Text(String),
    Number(u32),
    Flag(bool),
}
impl From<&str> for AppParam {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}
impl From<String> for AppParam {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}
impl From<u32> for AppParam {
    fn from(number: u32) -> Self {
        Self::Number(number)
    }
}
impl From<bool> for AppParam {
    fn from(flag: bool) -> Self {
        Self::Flag(flag)
    }
}
impl fmt::Display for AppParam {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text(text) => out.write_str(text),
            Self::Number(number) => number.fmt(out),
            Self::Flag(flag) => flag.fmt(out),
        }
    }
}

/// One change that settles an issue: write this value at this place.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct AppFix {
    pub path: String,
    pub value: AppParam,
}

/// One thing to know about a document. It never repeats a value of the document.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct AppIssue {
    pub code: AppIssueCode,
    /// Number of the rule, when the code stands for one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule: Option<&'static str>,
    pub level: AppIssueLevel,
    /// JSON Pointer to the place. A missing field is named by the place where it belongs.
    pub path: String,
    pub params: BTreeMap<&'static str, AppParam>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix: Option<AppFix>,
}

/// What a code means. The sentence has the parameters in braces.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AppRule {
    pub code: AppIssueCode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    pub level: AppIssueLevel,
    pub parameters: Vec<String>,
    pub message: String,
    /// A second sentence, used when its parameters are there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Catalogue {
    newest: u32,
    codes: Vec<AppRule>,
}

static CATALOGUE: LazyLock<Catalogue> =
    LazyLock::new(|| match serde_json::from_str(include_str!("rules.json")) {
        Ok(catalogue) => catalogue,
        Err(error) => panic!("invalid list of codes: {error}"),
    });

/// The newest version of the format that this crate knows.
#[must_use]
pub fn newest_app_spec_version() -> u32 {
    CATALOGUE.newest
}

/// Every code with its level and sentence. A code never changes its meaning.
#[must_use]
pub fn app_rules() -> &'static [AppRule] {
    &CATALOGUE.codes
}

fn rule_of(code: AppIssueCode) -> &'static AppRule {
    match app_rules().iter().find(|rule| rule.code == code) {
        Some(rule) => rule,
        None => panic!("the list of codes misses {}", code.as_str()),
    }
}

/// An issue with the rule and the level of its code, for a crate that checks more than the document.
#[must_use]
pub fn issue_of<const N: usize>(
    code: AppIssueCode,
    path: &str,
    params: [(&'static str, AppParam); N],
) -> AppIssue {
    let rule = rule_of(code);
    AppIssue {
        code,
        rule: rule.rule.as_deref(),
        level: rule.level,
        path: path.to_owned(),
        params: params.into(),
        fix: None,
    }
}

/// Put the parameters into a sentence. `None` when one of them is not there.
pub(crate) fn fill(text: &str, params: &BTreeMap<&'static str, AppParam>) -> Option<String> {
    let mut filled = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('{') {
        let (name, tail) = after.split_once('}')?;
        filled.push_str(before);
        write!(filled, "{}", params.get(name)?).ok()?;
        rest = tail;
    }
    Some(filled + rest)
}

/// The English sentence of the issue. A product may have its own in other languages.
impl fmt::Display for AppIssue {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let rule = rule_of(self.code);
        match fill(&rule.message, &self.params) {
            Some(message) => out.write_str(&message)?,
            None => out.write_str(&rule.message)?,
        }
        let hint = rule.hint.as_ref();
        if let Some(hint) = hint.and_then(|hint| fill(hint, &self.params)) {
            write!(out, " {hint}")?;
        }
        Ok(())
    }
}

/// Compare one step of two paths. An empty step comes first, so that the beginning of a path always
/// comes before its continuation. Then come positions in a list, by their number.
pub(crate) fn compare_steps(left: &str, right: &str) -> Ordering {
    let is_number = |step: &str| !step.is_empty() && step.bytes().all(|byte| byte.is_ascii_digit());
    if left.is_empty() || right.is_empty() {
        return left.len().cmp(&right.len());
    }
    match (is_number(left), is_number(right)) {
        (true, true) => left.len().cmp(&right.len()).then_with(|| left.cmp(right)),
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        (false, false) => left.cmp(right),
    }
}

fn compare_paths(left: &str, right: &str) -> Ordering {
    let mut steps = left.split('/').zip(right.split('/'));
    let first = steps
        .by_ref()
        .map(|(x, y)| compare_steps(x, y))
        .find(|order| order.is_ne());
    // Without a difference one path is the beginning of the other.
    first.unwrap_or_else(|| left.len().cmp(&right.len()))
}

/// Errors first, then by place, then by code. Entries of a list follow their position.
#[must_use]
pub fn compare_issues(left: &AppIssue, right: &AppIssue) -> Ordering {
    left.level
        .cmp(&right.level)
        .then_with(|| compare_paths(&left.path, &right.path))
        .then_with(|| left.code.as_str().cmp(right.code.as_str()))
}
