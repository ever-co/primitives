// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

// Written by tools/document-types.mjs from spec/app-spec/schema.json. Do not edit.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// Describes one app: how it is built, how it runs, what it needs and who may open it.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDocument {
    /// Version of the file around the app.
    #[serde(default, deserialize_with = "crate::read::there")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<Value>,
    /// Always `app`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Name of the app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Title of the app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The app.
    pub spec: AppSpec,
}

/// The app.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSpec {
    /// Always `app`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Version of this format. Without it the document has version 1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_spec_version: Option<u32>,
    /// Where the code comes from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<AppSource>,
    /// The template that the document was made from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blueprint: Option<AppBlueprint>,
    /// The licence of the code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license: Option<AppLicense>,
    /// How the app is shown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<AppDisplay>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub build: Option<AppBuild>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runtime: Option<AppRuntime>,
    /// Containers of the app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<AppComponent>>,
    /// Short form of the most common needs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dependencies: Option<AppDependencies>,
    /// Everything that the app needs around it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub needs: Option<Vec<AppNeed>>,
    /// Settings of the app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub env: Option<Vec<AppSetting>>,
    /// Work around a release.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jobs: Option<Vec<AppJob>>,
    /// Work on a schedule.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cron: Option<Vec<AppSchedule>>,
    /// How the app learns its address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domains: Option<AppDomains>,
    /// Who may open the app. A proposal: the person decides.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access: Option<AppAccess>,
    /// Models that the app uses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ai: Option<AppAi>,
    /// Accounts at other services that the app acts with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connections: Option<Vec<AppConnection>>,
    /// What agents can do with the app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<AppTools>,
    /// Events between apps.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<AppEvents>,
    /// Mail of the app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mail: Option<AppMail>,
    /// The app in a window of its own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desktop: Option<AppDesktop>,
    /// How the app is presented in a catalogue.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub catalog: Option<AppCatalog>,
    /// What is different on one kind of target.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub targets: Option<AppTargets>,
    /// What is different in one environment, by its name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub environments: Option<BTreeMap<String, AppEnvironment>>,
    /// Requests that must succeed before a release goes live.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smoke: Option<Vec<AppSmoke>>,
    /// Commands that a change must pass.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checks: Option<Vec<AppCheck>>,
    /// Rules for agents that change the code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agents: Option<AppAgents>,
    /// Take over changes of the project it comes from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upstream_sync: Option<AppUpstreamSync>,
    /// Offer own changes to the project it comes from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upstream_pull_requests: Option<AppUpstreamPullRequests>,
    /// How the app is set up.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provisioning: Option<AppProvisioning>,
}

/// Where the code comes from.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSource {
    /// How this repository relates to the project it comes from.
    pub relation: AppSourceRelation,
    /// The project it comes from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upstream: Option<AppSourceUpstream>,
    /// Branch to deploy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
}

/// How this repository relates to the project it comes from.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AppSourceRelation {
    Fork,
    PrivateCopy,
    Link,
}

/// The project it comes from.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSourceUpstream {
    /// Owner and name.
    pub repo: String,
    /// Main branch of that project.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_branch: Option<String>,
}

/// The template that the document was made from.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppBlueprint {
    /// Id of the template.
    pub id: String,
    /// Version of the template.
    pub version: String,
    /// Repository of the template.
    pub repo: String,
    /// Commit of the template.
    pub sha: String,
}

/// The licence of the code.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppLicense {
    /// Expression in the notation of SPDX.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spdx: Option<String>,
    /// What the licence allows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class: Option<AppLicenseClass>,
    /// Where the statement comes from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<AppLicenseSource>,
    /// Text to show with the app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notice: Option<String>,
    /// Address of the source code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_offer_url: Option<String>,
}

/// What the licence allows.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AppLicenseClass {
    Green,
    Amber,
    Red,
    Unknown,
}

/// Where the statement comes from.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AppLicenseSource {
    Detected,
    Blueprint,
    User,
}

/// How the app is shown.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDisplay {
    /// Name for people.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Files that no automatic change may touch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protected_paths: Option<Vec<String>>,
}

/// How the app is built.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppBuild {
    /// Where the build comes from. `auto` finds it out, `none` builds nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strategy: Option<AppBuildStrategy>,
    /// The command that builds the app, run in the folder of the repository.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// The Dockerfile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dockerfile: Option<String>,
    /// The folder that the build can see.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
    /// The stage of the Dockerfile to build.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// A finished image to use instead of a build.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// Values given to the build. They end up in the image, so none may be secret.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<Vec<AppBuildArg>>,
    /// Services that run beside the build only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub services: Option<Vec<AppBuildService>>,
    /// What the build may use.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resources: Option<AppBuildResources>,
}

/// Where the build comes from. `auto` finds it out, `none` builds nothing.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AppBuildStrategy {
    Dockerfile,
    Image,
    Auto,
    None,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppBuildArg {
    /// Name of the build argument.
    pub name: String,
    /// A fixed value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// Take the value of this entry of `env`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_env: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppBuildService {
    /// Host name of the service during the build.
    pub name: String,
    /// Image of the service.
    pub image: String,
    /// Port of the service.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<u32>,
    /// Settings of the service.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub env: Option<Vec<AppBuildServiceSetting>>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppBuildServiceSetting {
    /// Name of the setting.
    pub name: String,
    /// Value of the setting.
    pub value: String,
}

/// What the build may use.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppBuildResources {
    /// Number of processors.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu: Option<f64>,
    /// Memory, such as `4Gi`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory: Option<String>,
    /// When the build is stopped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_minutes: Option<u32>,
}

/// The form in which the app runs.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppRuntime {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub form: Option<AppForm>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub worker: Option<AppWorker>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#static: Option<AppStaticFiles>,
    /// Other forms of the same app, in order of preference. A target takes the first one that it supports.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alternatives: Option<Vec<AppRuntimeAlternative>>,
}

/// The form in which the app runs.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AppForm {
    Container,
    Worker,
    Static,
}

/// A JavaScript module that answers requests.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppWorker {
    /// The module after the build. It exports a `fetch` handler.
    pub entry: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assets: Option<AppAssets>,
    /// The date that fixes the behaviour of the runtime, such as `2026-01-31`. Never moved by itself.
    pub compatibility_date: String,
    /// Offer the modules of Node.js. On unless switched off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_compatibility: Option<bool>,
    /// What one request may use. Compared with the target.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<AppWorkerLimits>,
}

/// Files that are served without starting the app.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppAssets {
    /// Folder with the files after the build.
    pub dir: String,
    /// What an unknown path gets: the start page, the page `404.html`, or nothing so that the app decides.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_found: Option<AppAssetsNotFound>,
    /// Paths that always start the worker, also where a file exists.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_worker_first: Option<Vec<String>>,
}

/// What an unknown path gets: the start page, the page `404.html`, or nothing so that the app decides.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum AppAssetsNotFound {
    #[serde(rename = "index")]
    Index,
    #[serde(rename = "404")]
    V404,
    #[serde(rename = "none")]
    None,
}

/// What one request may use. Compared with the target.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppWorkerLimits {
    /// Milliseconds of processor time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_ms: Option<u32>,
    /// Memory, such as `128Mi`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory: Option<String>,
}

/// Files only, no code at run time.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStaticFiles {
    /// Folder with the files after the build.
    pub dir: String,
    /// What an unknown path gets: the start page or the page `404.html`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_found: Option<AppAssetsNotFound>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppRuntimeAlternative {
    pub form: AppForm,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub worker: Option<AppWorker>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#static: Option<AppStaticFiles>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppComponent {
    /// Name of the container.
    pub name: String,
    /// `web` answers requests, `worker` does not.
    pub role: AppComponentRole,
    /// Command instead of the one in the image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<Vec<String>>,
    /// Arguments of the command.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<Vec<String>>,
    /// Stage of the Dockerfile for this container.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// Port that the container listens on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replicas: Option<u32>,
    /// The container may write outside its volumes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub writable_root_filesystem: Option<bool>,
    /// Number of the user that runs the process.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_as_user: Option<u32>,
    /// How to see that the container works.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub probes: Option<AppComponentProbes>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resources: Option<AppResources>,
    /// Folders that outlive the container.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volumes: Option<Vec<AppComponentVolume>>,
}

/// `web` answers requests, `worker` does not.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AppComponentRole {
    Web,
    Worker,
}

/// How to see that the container works.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppComponentProbes {
    /// Asked until the container has started.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub startup: Option<AppProbe>,
    /// Asked before it gets requests.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub readiness: Option<AppProbe>,
    /// Asked to find out whether it must be restarted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub liveness: Option<AppProbe>,
}

/// Asked until the container has started.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppProbe {
    /// Path that answers with success.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http: Option<String>,
    /// Only open a connection to the port.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tcp: Option<bool>,
    /// Seconds between two tries.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_seconds: Option<u32>,
    /// Seconds until a try has failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<u32>,
    /// Seconds before the first try.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_delay_seconds: Option<u32>,
    /// Failed tries in a row that count as a failure.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure_threshold: Option<u32>,
}

/// What one copy may use.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppResources {
    /// Processor time that is kept free for it, such as `250m`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu: Option<String>,
    /// Memory that is kept free for it, such as `512Mi`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory: Option<String>,
    /// Most processor time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_limit: Option<String>,
    /// Most memory.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_limit: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppComponentVolume {
    /// Name of the volume.
    pub name: String,
    /// Where it appears in the container.
    pub path: String,
    /// Size, such as `10Gi`.
    pub size: String,
    /// Include it in backups.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backup: Option<bool>,
}

/// Short form of the most common needs.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDependencies {
    /// A PostgreSQL database.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postgres: Option<AppDependenciesPostgres>,
    /// A cache that speaks the Redis protocol.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redis: Option<AppDependenciesRedis>,
    /// Buckets for files.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object_storage: Option<AppDependenciesObjectStorage>,
    /// A server for outgoing mail.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smtp: Option<AppDependenciesSmtp>,
}

/// A PostgreSQL database.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDependenciesPostgres {
    /// Major version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<AppDependenciesPostgresVersion>,
    /// Also give an address without a pool.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_url: Option<bool>,
    /// Extensions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extensions: Option<Vec<String>>,
}

/// Major version.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum AppDependenciesPostgresVersion {
    #[serde(rename = "14")]
    V14,
    #[serde(rename = "15")]
    V15,
    #[serde(rename = "16")]
    V16,
    #[serde(rename = "17")]
    V17,
}

/// A cache that speaks the Redis protocol.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDependenciesRedis {
    /// Major version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<AppDependenciesRedisVersion>,
    /// What is dropped when memory is full.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maxmemory_policy: Option<AppDependenciesRedisMaxmemoryPolicy>,
    /// Keep the data over a restart.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub persistence: Option<bool>,
}

/// Major version.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum AppDependenciesRedisVersion {
    #[serde(rename = "7")]
    V7,
}

/// What is dropped when memory is full.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AppDependenciesRedisMaxmemoryPolicy {
    Noeviction,
    AllkeysLru,
    VolatileLru,
    AllkeysLfu,
    VolatileLfu,
}

/// Buckets for files.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDependenciesObjectStorage {
    /// Names of the buckets.
    pub buckets: Vec<String>,
    /// Buckets that everybody may read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_buckets: Option<Vec<String>>,
}

/// A server for outgoing mail.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDependenciesSmtp {
    /// The app does not start without it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
}

/// One thing that the app needs.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppNeed {
    /// Name of the need. The app finds it under this name.
    pub name: String,
    /// The app works without it. The person is asked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub optional: Option<bool>,
    /// The person may give the address of an own one instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external: Option<AppNeedExternal>,
    /// Entries of one group are asked for and switched off together.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    /// What the app does with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purpose: Option<String>,
    /// What the app needs, by its `type`.
    #[serde(flatten)]
    pub kind: AppNeedKind,
}

/// The types of a need with the fields that only they have.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum AppNeedKind {
    Sql(AppSqlNeed),
    Files(AppFilesNeed),
    KeyValue(AppKeyValueNeed),
    Queue(AppQueueNeed),
    State(AppStateNeed),
    Cache(AppCacheNeed),
    Vectors(AppVectorsNeed),
    Browser,
    Steps(AppStepsNeed),
    Images,
    App(AppOtherAppNeed),
    Metrics,
    Outbound(AppOutboundNeed),
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSqlNeed {
    /// Engines that the app works with, in order of preference. `any` means that it uses no dialect of its own.
    pub engines: Vec<AppSqlEngine>,
    /// Least version of the engine.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Extensions of the engine.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extensions: Option<Vec<String>>,
    /// Changes of the tables.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub migrations: Option<AppSqlMigrations>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppFilesNeed {
    /// Everybody may read the files.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public: Option<bool>,
    /// Size of the largest file in MB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_object_mb: Option<u32>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppKeyValueNeed {
    /// Whether a new value is seen at once (`strong`) or after a while.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consistency: Option<AppKeyValueConsistency>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppQueueNeed {
    /// How often a failed message is tried again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_retries: Option<u32>,
    /// Keep messages that failed for good.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dead_letter: Option<bool>,
    /// How messages reach an app that is no worker.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consumer: Option<AppQueueConsumer>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStateNeed {
    /// Names of the classes that the module exports.
    pub classes: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppCacheNeed {
    /// Protocol that the app speaks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protocol: Option<AppCacheProtocol>,
    /// Least version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppVectorsNeed {
    /// Length of a vector.
    pub dimensions: u32,
    /// How two vectors are compared.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metric: Option<AppVectorsMetric>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStepsNeed {
    /// Names of the classes that the module exports.
    pub classes: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppOtherAppNeed {
    /// Path of the other app that answers 200 without a sign-in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health: Option<String>,
    /// Entry of the catalogue that is offered first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggest: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppOutboundNeed {
    /// The hosts. They are shown to the person who installs the app.
    pub hosts: Vec<AppOutboundHost>,
}

/// The person may give the address of an own one instead.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AppNeedExternal {
    Allowed,
}

/// Engine.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AppSqlEngine {
    Sqlite,
    Postgres,
    Mysql,
    Any,
}

/// Changes of the tables.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSqlMigrations {
    /// Folder with the migrations, run in the order of their names.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dir: Option<String>,
    /// A command that runs the migrations instead, in the container of the app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// Migrations that the previous release cannot run with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contract: Option<Vec<String>>,
    /// Whether the previous release can run after the command (`expand`) or not (`contract`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_phase: Option<AppSqlMigrationsCommandPhase>,
}

/// Whether the previous release can run after the command (`expand`) or not (`contract`).
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AppSqlMigrationsCommandPhase {
    Expand,
    Contract,
}

/// Whether a new value is seen at once (`strong`) or after a while.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AppKeyValueConsistency {
    Eventual,
    Strong,
}

/// How messages reach an app that is no worker.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppQueueConsumer {
    /// Path that gets the messages.
    pub path: String,
}

/// Protocol that the app speaks.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AppCacheProtocol {
    Redis,
}

/// How two vectors are compared.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AppVectorsMetric {
    Cosine,
    Euclidean,
    DotProduct,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(untagged)]
pub enum AppOutboundHost {
    Text(String),
    Entry(AppOutboundHostEntry),
}

/// Host with its own reason.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppOutboundHostEntry {
    /// Host.
    pub host: String,
    /// What the app does with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purpose: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSetting {
    /// Name of the setting.
    pub name: String,
    /// Keep the value secret.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret: Option<bool>,
    /// When the app needs it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phase: Option<AppSettingPhase>,
    /// What the setting is for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// A fixed value. Never write a secret here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// A value of the platform or of a need, such as `${app.url}`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Text with such values inside.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    /// Let the platform make the value once.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generate: Option<AppSettingGenerate>,
    /// What a value must look like.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub validate: Option<AppSettingValidate>,
    /// Ask the person who installs the app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<AppSettingPrompt>,
}

/// When the app needs it.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AppSettingPhase {
    Runtime,
    Build,
    Both,
}

/// Let the platform make the value once.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettingGenerate {
    /// Kind of the value.
    pub kind: AppSettingGenerateKind,
    /// Number of random bytes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u32>,
    /// Number of characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length: Option<u32>,
    /// Characters to choose from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alphabet: Option<AppSettingGenerateAlphabet>,
    /// Kind and format of a pair of keys.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keypair: Option<AppSettingGenerateKeypair>,
    /// Whether the value is renewed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rotate: Option<AppSettingGenerateRotate>,
}

/// Kind of the value.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AppSettingGenerateKind {
    Base64,
    Hex,
    Chars,
    Uuid,
    Keypair,
}

/// Characters to choose from.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AppSettingGenerateAlphabet {
    Alnum,
    AlnumSymbols,
    HexLower,
    Base64url,
}

/// Kind and format of a pair of keys.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettingGenerateKeypair {
    /// Kind of the keys.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<AppSettingGenerateKeypairType>,
    /// How the keys are written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<AppSettingGenerateKeypairFormat>,
    /// Secret of `env` that protects the private key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password_env: Option<String>,
}

/// Kind of the keys.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum AppSettingGenerateKeypairType {
    #[serde(rename = "ed25519")]
    Ed25519,
    #[serde(rename = "ec-p256")]
    EcP256,
    #[serde(rename = "rsa-2048")]
    Rsa2048,
    #[serde(rename = "rsa-4096")]
    Rsa4096,
}

/// How the keys are written.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AppSettingGenerateKeypairFormat {
    Pem,
    Base64urlRaw,
    Pkcs12,
}

/// Whether the value is renewed.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AppSettingGenerateRotate {
    Never,
}

/// What a value must look like.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettingValidate {
    /// Exact number of characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length: Option<u32>,
    /// Least number of characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_length: Option<u32>,
    /// Most characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_length: Option<u32>,
    /// Regular expression that is found in the value. Write `^` and `$` for the whole value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
}

/// Ask the person who installs the app.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettingPrompt {
    /// What to enter and where to find it.
    pub description: String,
    /// The app does not start without it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// An example, never a real secret.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub example: Option<String>,
    /// Settings with the same group are asked for together.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppJob {
    /// Name of the job.
    pub name: String,
    /// When it runs.
    pub when: AppJobWhen,
    /// Container whose image and settings it uses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component: Option<String>,
    /// Command to run.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<Vec<String>>,
    /// Request to send instead of a command.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http: Option<AppHttpCall>,
    /// When it is stopped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<u32>,
    /// How often it is tried again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retries: Option<u32>,
}

/// When it runs.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AppJobWhen {
    PreDeploy,
    FirstDeploy,
    PostDeploy,
}

/// A request to the app.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppHttpCall {
    /// Method of the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<AppHttpCallMethod>,
    /// Path of the request.
    pub path: String,
    /// Body of the request, sent as JSON.
    #[serde(default, deserialize_with = "crate::read::there")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<Value>,
    /// Secret of `env` that is sent in `Authorization`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_env: Option<String>,
    /// Send the secret as a bearer token or as it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_scheme: Option<AppHttpCallAuthScheme>,
    /// What counts as success.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expect: Option<AppHttpCallExpect>,
}

/// Method of the request.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum AppHttpCallMethod {
    GET,
    POST,
    PUT,
    PATCH,
    DELETE,
}

/// Send the secret as a bearer token or as it is.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AppHttpCallAuthScheme {
    Bearer,
    Raw,
}

/// What counts as success.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppHttpCallExpect {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<Vec<u32>>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSchedule {
    /// Name of the schedule.
    pub name: String,
    /// Five fields: minute, hour, day, month, weekday.
    pub schedule: String,
    /// Container whose image and settings it uses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component: Option<String>,
    /// Command to run.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<Vec<String>>,
    /// Request to send instead of a command.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http: Option<AppHttpCall>,
    /// When it is stopped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<u32>,
    /// Whether a run may start while the last one is still running.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub concurrency: Option<AppScheduleConcurrency>,
    /// Whether the schedule runs. On unless switched off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

/// Whether a run may start while the last one is still running.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AppScheduleConcurrency {
    Forbid,
    Allow,
}

/// How the app learns its address.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDomains {
    /// Container that people reach.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_component: Option<String>,
    /// Settings that hold the public address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_url_env: Option<Vec<String>>,
    /// What a new address needs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_change: Option<AppDomainsOnChange>,
    /// The app calls itself by its public address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub needs_hairpin: Option<bool>,
}

/// What a new address needs.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AppDomainsOnChange {
    Restart,
    Rebuild,
}

/// Who may open the app. A proposal: the person decides.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppAccess {
    /// Who may open the app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<AppAccessDefault>,
    /// Paths that need no sign-in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_routes: Option<Vec<AppAccessPublicRoute>>,
    /// Roles besides `user` and `admin`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<AppAccessRole>>,
    /// How the app learns who the person is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sign_in: Option<AppAccessSignIn>,
    /// Other sites whose pages may call the app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreign_origins: Option<Vec<String>>,
    /// Who answers the question of a browser before a request from another site.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cors: Option<AppAccessCors>,
    /// Other sites that may show the app in a frame.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frameable: Option<Vec<String>>,
    /// Whether other sites may load files of the app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource_policy: Option<AppAccessResourcePolicy>,
    /// Administrators of the workspace may open the app without being asked for a reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub admins_may_open: Option<bool>,
}

/// Who may open the app.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AppAccessDefault {
    Members,
    Invited,
    SignedIn,
    Public,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppAccessPublicRoute {
    /// An exact path, or everything below one when it ends with `/*`.
    pub path: String,
    /// Methods that are public. Without it `GET` and `HEAD`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub methods: Option<Vec<AppAccessPublicRouteMethod>>,
    /// For other systems. No session is looked at, the app checks the caller itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_only: Option<bool>,
}

/// Method.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum AppAccessPublicRouteMethod {
    GET,
    HEAD,
    POST,
    PUT,
    PATCH,
    DELETE,
    OPTIONS,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppAccessRole {
    /// Name of the role.
    pub name: String,
    /// What it allows.
    pub description: String,
}

/// How the app learns who the person is.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppAccessSignIn {
    /// A signed token, named header fields, OpenID Connect, or accounts of its own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<AppAccessSignInMode>,
    /// Names of the header fields for the mode `headers`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<AppAccessSignInHeaders>,
    /// Settings for the mode `oidc`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oidc: Option<AppAccessSignInOidc>,
}

/// A signed token, named header fields, OpenID Connect, or accounts of its own.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AppAccessSignInMode {
    Identity,
    Headers,
    Oidc,
    Own,
}

/// Names of the header fields for the mode `headers`.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppAccessSignInHeaders {
    /// Field with the id of the person.
    pub user: String,
    /// Field with the mail address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Field with the name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Field with the roles.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roles: Option<String>,
}

/// Settings for the mode `oidc`.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppAccessSignInOidc {
    /// Names of the settings that the app reads.
    pub env: AppAccessSignInOidcEnv,
}

/// Names of the settings that the app reads.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppAccessSignInOidcEnv {
    /// Address of the issuer.
    pub issuer: String,
    /// Id of the client.
    pub client_id: String,
    /// Secret of the client.
    pub client_secret: String,
    /// Path that the person returns to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_path: Option<String>,
}

/// Who answers the question of a browser before a request from another site.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AppAccessCors {
    Gateway,
    App,
}

/// Whether other sites may load files of the app.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AppAccessResourcePolicy {
    SameOrigin,
    CrossOrigin,
}

/// Models that the app uses.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppAi {
    /// Classes of models. The person chooses the model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub classes: Option<Vec<AppAiClass>>,
    /// A suggestion. The person sets the real limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_monthly_limit: Option<AppAiSuggestedMonthlyLimit>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppAiClass {
    /// Class of the model.
    pub name: AppAiClassName,
    /// What the app does with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purpose: Option<String>,
    /// The app does not work without it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// Entries of one group are asked for and switched off together.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

/// Class of the model.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AppAiClassName {
    Chat,
    Fast,
    Reasoning,
    Embeddings,
    SpeechToText,
    TextToSpeech,
    Image,
}

/// A suggestion. The person sets the real limit.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppAiSuggestedMonthlyLimit {
    /// Amount for one month.
    pub amount: f64,
    /// Currency, such as `USD`.
    pub currency: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConnection {
    /// The other service.
    pub provider: String,
    /// What the app may do there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scopes: Option<Vec<String>>,
    /// Act for the person or for the app itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#as: Option<AppConnectionAs>,
    /// What the app does with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purpose: Option<String>,
    /// The app works without it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub optional: Option<bool>,
    /// Entries of one group are asked for and switched off together.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

/// Act for the person or for the app itself.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AppConnectionAs {
    Person,
    App,
}

/// What agents can do with the app.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppTools {
    /// Description of the interface as OpenAPI.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub openapi: Option<String>,
    /// Operations that become tools. Without it all.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include: Option<Vec<String>>,
    /// Path of the MCP server in the app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcp: Option<String>,
    /// Offer the tools on the command line too.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cli: Option<bool>,
}

/// Events between apps.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppEvents {
    /// Events that the app sends.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emits: Option<Vec<AppEventsEmit>>,
    /// Events that the app wants to get.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listens: Option<Vec<AppEventsListen>>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppEventsEmit {
    /// Name of the event.
    pub name: String,
    /// JSON Schema of its data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppEventsListen {
    /// Name of the event.
    pub name: String,
    /// Path that gets the event.
    pub path: String,
}

/// Mail of the app.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppMail {
    /// The app sends mail.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sends: Option<bool>,
    /// The app gets mail.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receives: Option<AppMailReceives>,
}

/// The app gets mail.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppMailReceives {
    /// Path that gets the mail.
    pub path: String,
}

/// The app in a window of its own.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDesktop {
    /// Square PNG with 1024 pixels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// The first window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<AppDesktopWindow>,
    /// What the app may do on the computer. The person is asked at first use.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub abilities: Option<Vec<AppDesktopAbility>>,
    /// Keys that work in every program.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shortcuts: Option<Vec<AppDesktopShortcut>>,
    /// The app on this computer, without a server.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local: Option<AppDesktopLocal>,
}

/// The first window.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDesktopWindow {
    /// Width.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// Height.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// Least width.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_width: Option<u32>,
    /// Least height.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_height: Option<u32>,
    /// Look of the title bar.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_bar: Option<AppDesktopWindowTitleBar>,
}

/// Look of the title bar.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AppDesktopWindowTitleBar {
    Normal,
    Compact,
}

/// Ability.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum AppDesktopAbility {
    #[serde(rename = "notifications")]
    Notifications,
    #[serde(rename = "files.open")]
    FilesOpen,
    #[serde(rename = "files.save")]
    FilesSave,
    #[serde(rename = "clipboard.write")]
    ClipboardWrite,
    #[serde(rename = "shortcut")]
    Shortcut,
    #[serde(rename = "autostart")]
    Autostart,
    #[serde(rename = "microphone.transcribe")]
    MicrophoneTranscribe,
    #[serde(rename = "system-audio.transcribe")]
    SystemAudioTranscribe,
    #[serde(rename = "microphone.record")]
    MicrophoneRecord,
    #[serde(rename = "system-audio.record")]
    SystemAudioRecord,
    #[serde(rename = "insert-text")]
    InsertText,
    #[serde(rename = "window")]
    Window,
    #[serde(rename = "open-link")]
    OpenLink,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDesktopShortcut {
    /// Name of the shortcut in the code.
    pub id: String,
    /// Keys, such as `Ctrl+Shift+Space`. The person may change them.
    pub default: String,
    /// What it does.
    pub description: String,
}

/// The app on this computer, without a server.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDesktopLocal {
    /// The app can run on this computer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supported: Option<bool>,
    /// Where its data is kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<AppDesktopLocalData>,
}

/// Where its data is kept.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AppDesktopLocalData {
    Local,
}

/// How the app is presented in a catalogue.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppCatalog {
    /// One sentence about the app.
    pub summary: String,
    /// Markdown file with the long text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Where people find the app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub categories: Option<Vec<String>>,
    /// Pictures of the app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub screenshots: Option<Vec<String>>,
    /// Website of the app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub homepage: Option<String>,
    /// Where people get help: an address or a mail address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub support: Option<String>,
    /// List of changes: a file or an address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changelog: Option<String>,
    /// What happens with personal data: a file or an address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub privacy: Option<String>,
    /// The texts in other languages, by language such as `de`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub translations: Option<BTreeMap<String, AppCatalogTranslation>>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppCatalogTranslation {
    /// One sentence about the app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Markdown file with the long text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// What is different on one kind of target.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppTargets {
    /// An edge cloud.
    #[serde(rename = "edge-cloud", skip_serializing_if = "Option::is_none")]
    pub edge_cloud: Option<AppTarget>,
    /// A cluster.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kubernetes: Option<AppTarget>,
    /// A server.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node: Option<AppTarget>,
    /// This computer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local: Option<AppTarget>,
}

/// An edge cloud.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppTarget {
    /// False when the app cannot run there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supported: Option<bool>,
    /// Why not, for the person who chooses a target.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Another form there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runtime: Option<AppRuntime>,
    /// Another build there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub build: Option<AppBuild>,
    /// Other engines there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub needs: Option<Vec<AppTargetNeed>>,
    /// Other resources and copies there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<AppTargetComponent>>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppTargetNeed {
    /// Name of the entry that is changed.
    pub name: String,
    /// Engines in order of preference.
    pub engines: Vec<AppSqlEngine>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppTargetComponent {
    /// Name of the entry that is changed.
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resources: Option<AppResources>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replicas: Option<u32>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppEnvironment {
    /// Other values there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub env: Option<Vec<AppSetting>>,
    /// Who may open the app there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access: Option<AppEnvironmentAccess>,
    /// Other resources there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<AppEnvironmentComponent>>,
    /// Schedules that are on or off there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cron: Option<Vec<AppEnvironmentSchedule>>,
}

/// Who may open the app there.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppEnvironmentAccess {
    /// Only narrower than in the document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<AppAccessDefault>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppEnvironmentComponent {
    /// Name of the entry that is changed.
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resources: Option<AppResources>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppEnvironmentSchedule {
    /// Name of the entry that is changed.
    pub name: String,
    /// Whether the schedule runs.
    pub enabled: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSmoke {
    /// Name of the test.
    pub name: String,
    /// The request.
    pub http: AppSmokeHttp,
    /// Container to ask.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component: Option<String>,
    /// What counts as success.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expect: Option<AppSmokeExpect>,
    /// Test each release or the first one only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub when: Option<AppSmokeWhen>,
}

/// The request.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSmokeHttp {
    /// Method of the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<AppSmokeHttpMethod>,
    /// Path of the request.
    pub path: String,
    /// Body of the request, sent as JSON.
    #[serde(default, deserialize_with = "crate::read::there")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<Value>,
}

/// Method of the request.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum AppSmokeHttpMethod {
    GET,
    HEAD,
    POST,
}

/// What counts as success.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSmokeExpect {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<Vec<u32>>,
    /// Texts that must be in the answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body_contains: Option<Vec<String>>,
    /// Texts that must not be in the answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body_not_contains: Option<Vec<String>>,
    /// Most milliseconds until the answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_latency_ms: Option<u32>,
}

/// Test each release or the first one only.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AppSmokeWhen {
    Always,
    FirstDeploy,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppCheck {
    /// Name of the check.
    pub name: String,
    /// Command to run.
    pub command: String,
    /// A change that fails is not merged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// When it is stopped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<u32>,
}

/// Rules for agents that change the code.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppAgents {
    /// Files with instructions for them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instruction_files: Option<Vec<String>>,
    /// Most changed lines in one change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_pull_request_changed_lines: Option<u32>,
    /// Most changed files in one change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_pull_request_changed_files: Option<u32>,
    /// Files whose change a person must merge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_human_merge_paths: Option<Vec<String>>,
}

/// Take over changes of the project it comes from.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppUpstreamSync {
    /// Whether it is on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Five fields: minute, hour, day, month, weekday.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule: Option<String>,
    /// How changes are taken over.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<AppUpstreamSyncMode>,
    /// Branch to follow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
}

/// How changes are taken over.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AppUpstreamSyncMode {
    Merge,
}

/// Offer own changes to the project it comes from.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppUpstreamPullRequests {
    /// Whether it is on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// A person must agree first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_approval: Option<bool>,
    /// Most open offers at a time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_open: Option<u32>,
}

/// How the app is set up.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppProvisioning {
    /// Set it up again when the document changes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_reprovision: Option<bool>,
}
