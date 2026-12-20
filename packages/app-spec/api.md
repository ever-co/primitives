# API report

## dist/index.d.cts

```ts
type AppIssueLevel = 'error' | 'warning' | 'info';
type AppIssueCode = 'required' | 'invalid_type' | 'invalid_enum' | 'out_of_range' | 'pattern' | 'path_outside_repository' | 'unknown_field' | 'unknown_field_newer_version' | 'override_not_allowed' | 'needs_spec_version_2' | 'newer_version_not_effective' | 'web_component_needs_port' | 'worker_port_forbidden' | 'worker_probe_without_port' | 'strategy_requires_components' | 'components_require_strategy' | 'primary_component_invalid' | 'duplicate_name' | 'env_source_count' | 'literal_secret_value' | 'generated_not_secret' | 'literal_secret_in_build_args' | 'prompt_example_secret' | 'upstream_pr_approval_required' | 'upstream_forbidden_for_link' | 'upstream_sync_requires_upstream' | 'upstream_prs_require_fork' | 'component_ref_unknown' | 'http_job_requires_web_component' | 'limit_below_request' | 'volume_replicas' | 'image_not_pinned' | 'advisory_check' | 'schedule_too_frequent' | 'cron_invalid' | 'reserved_env_name' | 'license_declared_mismatch' | 'keypair_format_unsupported' | 'keypair_password_invalid' | 'sourceOfferMissing' | 'public_bucket_undeclared' | 'blueprint_repo_outside_org' | 'exactly_one_of' | 'reference_syntax' | 'reference_unresolved' | 'secret_reference_not_secret' | 'phase_mismatch' | 'template_cycle' | 'template_too_deep' | 'generate_validate_conflict' | 'pattern_unsupported' | 'secret_build_arg' | 'auth_env_not_secret' | 'form_forbids_field' | 'public_route_too_wide' | 'public_access_proposed' | 'purpose_missing' | 'secret_in_document' | 'reserved_name' | 'need_declared_twice' | 'environment_wider_access' | 'category_unknown' | 'override_unknown_name' | 'environment_shows_secret' | 'target_excluded' | 'form_unavailable' | 'sql_engine_unavailable' | 'settled_engine_unavailable' | 'need_unavailable' | 'need_option_missing' | 'sqlite_one_copy' | 'sign_in_mode_unavailable' | 'limit_above_target' | 'service_unavailable' | 'rights_waiting' | 'preview_rights_withheld' | 'file_too_large' | 'yaml_syntax' | 'duplicate_key' | 'yaml_alias_limit';
/** One thing to know about a document. It never repeats a value of the document. */
interface AppIssue {
  readonly code: AppIssueCode;
  /** Number of the rule, when the code stands for one. */
  readonly rule?: string;
  readonly level: AppIssueLevel;
  /** JSON Pointer to the place. A missing field is named by the place where it belongs. */
  readonly path: string;
  readonly params: Readonly<Record<string, string | number>>;
  /** One change that settles the issue: write this value at this place. */
  readonly fix?: {
    readonly path: string;
    readonly value: string | number | boolean;
  };
}
/** What a code means. The sentence has the parameters in braces. */
interface AppRule {
  readonly code: AppIssueCode;
  readonly rule?: string;
  readonly level: AppIssueLevel;
  readonly parameters: readonly string[];
  readonly message: string;
  /** A second sentence, used when its parameters are there. */
  readonly hint?: string;
}
/** The newest version of the format that this package knows. */
export declare const newestAppSpecVersion: number;
/** Every code with its level and sentence. A code never changes its meaning. */
export declare const appRules: readonly AppRule[];
/** An issue with the rule and the level of its code, for a package that checks more than the document. */
export declare function issueOf(code: AppIssueCode, path: string, params?: AppIssue['params'], fix?: AppIssue['fix'], level?: AppIssueLevel): AppIssue;
/** The English sentence of an issue. A product may have its own in other languages. */
export declare function describeIssue(issue: AppIssue): string;
/** Errors first, then by place, then by code. Entries of a list follow their position. */
export declare function compareIssues(a: AppIssue, b: AppIssue): number;
/** The categories in which people find an app. */
export declare const appCategories: readonly string[];
/** Something that the app may use and that a person is asked for. */
type AppRight = 'model' | 'connection' | 'host';
interface AccessFacts {
  /** Whether a right has a description that a person can read, so that the document needs none. */
  readonly hasDescription?: (right: AppRight, name: string) => boolean;
}
/** Where an app runs. A place that the document says nothing about changes nothing. */
interface AppPlace {
  /** Kind of the target, such as `node`. */
  readonly target?: string;
  /** Name of the environment, such as `staging`. */
  readonly environment?: string;
}
/** Places in a resolved document that come from another place of the original, as JSON Pointers. */
type AppOrigins = Readonly<Record<string, string>>;
interface ResolvedDocument {
  /** The document with all changes in it, and without the blocks `targets` and `environments`. */
  readonly document: unknown;
  readonly origins: AppOrigins;
}
/**
 * The document as it is for one place: first with the changes for the target, then with those for the environment, which
 * have the last word. A block keeps the fields that a change does not name. In `env`, `build.args` and `build.services`
 * an entry replaces the one with its name, or comes at the end. Only `runtime` is replaced as a whole. A setting that is
 * a secret in the document stays one.
 *
 * Check the document first, this function does not look for mistakes. Nothing is changed in the given document.
 *
 * A document of version 1 has no changes and comes back as it is.
 */
export declare function resolveDocument(document: unknown, place: AppPlace): ResolvedDocument;
/** The place in the original document for a place in the resolved one. */
export declare function originOf(origins: AppOrigins, path: string): string;
/**
 * What only the caller can know. A rule whose fact is missing is left out. With a `target` or an `environment` the
 * document is judged as it is there, and without both as it stands.
 */
interface AppFacts extends AccessFacts, AppPlace {
  /** Whether everybody can read the repository with the app's source code. */
  readonly repositoryIsPublic?: boolean;
  /** Class of a licence by its SPDX expression, such as `green`. Undefined when it is not known. */
  readonly licenseClass?: (spdx: string) => string | undefined;
  /** Whether a text looks like a real secret. */
  readonly looksSecret?: (text: string) => boolean;
  /** Whether an image without a digest is an error instead of a warning. */
  readonly requirePinnedImage?: boolean;
  /**
   * Whether a regular expression is found in a text. Undefined when the expression cannot be read. Use an engine that
   * always ends in good time, because the document says what it has to look for.
   */
  readonly matchesPattern?: (pattern: string, text: string) => boolean | undefined;
}
/**
 * Check a document that a YAML or JSON parser has read. It runs nothing, reads nothing else and changes nothing.
 * The issues come sorted: errors first, then by place, then by code. A document that is nested too deeply gets only
 * one issue. Only the first 200 issues name a similar field.
 *
 * Some rules need to know more than the document. Give what you know in `facts`. The changes for a target or an
 * environment can make a document wrong that is correct without them, so check it once for each place where the app runs.
 */
export declare function checkDocument(document: unknown, facts?: AppFacts): AppIssue[];
/** Describes one app: how it is built, how it runs, what it needs and who may open it. */
interface AppDocument {
  /** Version of the file around the app. */
  readonly version?: unknown;
  /** Always `app`. */
  readonly kind?: 'app';
  /** Name of the app. */
  readonly name?: string;
  /** Title of the app. */
  readonly title?: string;
  /** The app. */
  readonly spec: AppSpec;
}
/** The app. */
interface AppSpec {
  /** Always `app`. */
  readonly kind?: 'app';
  /** Version of this format. Without it the document has version 1. */
  readonly appSpecVersion?: number;
  /** Where the code comes from. */
  readonly source?: AppSource;
  /** The template that the document was made from. */
  readonly blueprint?: AppBlueprint;
  /** The licence of the code. */
  readonly license?: AppLicense;
  /** How the app is shown. */
  readonly display?: AppDisplay;
  readonly build?: AppBuild;
  readonly runtime?: AppRuntime;
  /** Containers of the app. */
  readonly components?: readonly AppComponent[];
  /** Short form of the most common needs. */
  readonly dependencies?: AppDependencies;
  /** Everything that the app needs around it. */
  readonly needs?: readonly AppNeed[];
  /** Settings of the app. */
  readonly env?: readonly AppSetting[];
  /** Work around a release. */
  readonly jobs?: readonly AppJob[];
  /** Work on a schedule. */
  readonly cron?: readonly AppSchedule[];
  /** How the app learns its address. */
  readonly domains?: AppDomains;
  /** Who may open the app. A proposal: the person decides. */
  readonly access?: AppAccess;
  /** Models that the app uses. */
  readonly ai?: AppAi;
  /** Accounts at other services that the app acts with. */
  readonly connections?: readonly AppConnection[];
  /** What agents can do with the app. */
  readonly tools?: AppTools;
  /** Events between apps. */
  readonly events?: AppEvents;
  /** Mail of the app. */
  readonly mail?: AppMail;
  /** The app in a window of its own. */
  readonly desktop?: AppDesktop;
  /** How the app is presented in a catalogue. */
  readonly catalog?: AppCatalog;
  /** What is different on one kind of target. */
  readonly targets?: AppTargets;
  /** What is different in one environment, by its name. */
  readonly environments?: {
    readonly [name: string]: AppEnvironment;
  };
  /** Requests that must succeed before a release goes live. */
  readonly smoke?: readonly AppSmoke[];
  /** Commands that a change must pass. */
  readonly checks?: readonly AppCheck[];
  /** Rules for agents that change the code. */
  readonly agents?: AppAgents;
  /** Take over changes of the project it comes from. */
  readonly upstreamSync?: AppUpstreamSync;
  /** Offer own changes to the project it comes from. */
  readonly upstreamPullRequests?: AppUpstreamPullRequests;
  /** How the app is set up. */
  readonly provisioning?: AppProvisioning;
}
/** Where the code comes from. */
interface AppSource {
  /** How this repository relates to the project it comes from. */
  readonly relation: AppSourceRelation;
  /** The project it comes from. */
  readonly upstream?: AppSourceUpstream;
  /** Branch to deploy. */
  readonly branch?: string;
}
/** How this repository relates to the project it comes from. */
type AppSourceRelation = 'fork' | 'private-copy' | 'link';
/** The project it comes from. */
interface AppSourceUpstream {
  /** Owner and name. */
  readonly repo: string;
  /** Main branch of that project. */
  readonly defaultBranch?: string;
}
/** The template that the document was made from. */
interface AppBlueprint {
  /** Id of the template. */
  readonly id: string;
  /** Version of the template. */
  readonly version: string;
  /** Repository of the template. */
  readonly repo: string;
  /** Commit of the template. */
  readonly sha: string;
}
/** The licence of the code. */
interface AppLicense {
  /** Expression in the notation of SPDX. */
  readonly spdx?: string;
  /** What the licence allows. */
  readonly class?: AppLicenseClass;
  /** Where the statement comes from. */
  readonly source?: AppLicenseSource;
  /** Text to show with the app. */
  readonly notice?: string;
  /** Address of the source code. */
  readonly sourceOfferUrl?: string;
}
/** What the licence allows. */
type AppLicenseClass = 'green' | 'amber' | 'red' | 'unknown';
/** Where the statement comes from. */
type AppLicenseSource = 'detected' | 'blueprint' | 'user';
/** How the app is shown. */
interface AppDisplay {
  /** Name for people. */
  readonly name?: string;
  /** Files that no automatic change may touch. */
  readonly protectedPaths?: readonly string[];
}
/** How the app is built. */
interface AppBuild {
  /** Where the build comes from. `auto` finds it out, `none` builds nothing. */
  readonly strategy?: AppBuildStrategy;
  /** The command that builds the app, run in the folder of the repository. */
  readonly command?: string;
  /** The Dockerfile. */
  readonly dockerfile?: string;
  /** The folder that the build can see. */
  readonly context?: string;
  /** The stage of the Dockerfile to build. */
  readonly target?: string;
  /** A finished image to use instead of a build. */
  readonly image?: string;
  /** Values given to the build. They end up in the image, so none may be secret. */
  readonly args?: readonly AppBuildArg[];
  /** Services that run beside the build only. */
  readonly services?: readonly AppBuildService[];
  /** What the build may use. */
  readonly resources?: AppBuildResources;
}
/** Where the build comes from. `auto` finds it out, `none` builds nothing. */
type AppBuildStrategy = 'dockerfile' | 'image' | 'auto' | 'none';
interface AppBuildArg {
  /** Name of the build argument. */
  readonly name: string;
  /** A fixed value. */
  readonly value?: string;
  /** Take the value of this entry of `env`. */
  readonly fromEnv?: string;
}
interface AppBuildService {
  /** Host name of the service during the build. */
  readonly name: string;
  /** Image of the service. */
  readonly image: string;
  /** Port of the service. */
  readonly port?: number;
  /** Settings of the service. */
  readonly env?: readonly AppBuildServiceSetting[];
}
interface AppBuildServiceSetting {
  /** Name of the setting. */
  readonly name: string;
  /** Value of the setting. */
  readonly value: string;
}
/** What the build may use. */
interface AppBuildResources {
  /** Number of processors. */
  readonly cpu?: number;
  /** Memory, such as `4Gi`. */
  readonly memory?: string;
  /** When the build is stopped. */
  readonly timeoutMinutes?: number;
}
/** The form in which the app runs. */
interface AppRuntime {
  readonly form?: AppForm;
  readonly worker?: AppWorker;
  readonly static?: AppStaticFiles;
  /** Other forms of the same app, in order of preference. A target takes the first one that it supports. */
  readonly alternatives?: readonly AppRuntimeAlternative[];
}
/** The form in which the app runs. */
type AppForm = 'container' | 'worker' | 'static';
/** A JavaScript module that answers requests. */
interface AppWorker {
  /** The module after the build. It exports a `fetch` handler. */
  readonly entry: string;
  readonly assets?: AppAssets;
  /** The date that fixes the behaviour of the runtime, such as `2026-01-31`. Never moved by itself. */
  readonly compatibilityDate: string;
  /** Offer the modules of Node.js. On unless switched off. */
  readonly nodeCompatibility?: boolean;
  /** What one request may use. Compared with the target. */
  readonly limits?: AppWorkerLimits;
}
/** Files that are served without starting the app. */
interface AppAssets {
  /** Folder with the files after the build. */
  readonly dir: string;
  /** What an unknown path gets: the start page, the page `404.html`, or nothing so that the app decides. */
  readonly notFound?: AppAssetsNotFound;
  /** Paths that always start the worker, also where a file exists. */
  readonly runWorkerFirst?: readonly string[];
}
/** What an unknown path gets: the start page, the page `404.html`, or nothing so that the app decides. */
type AppAssetsNotFound = 'index' | '404' | 'none';
/** What one request may use. Compared with the target. */
interface AppWorkerLimits {
  /** Milliseconds of processor time. */
  readonly cpuMs?: number;
  /** Memory, such as `128Mi`. */
  readonly memory?: string;
}
/** Files only, no code at run time. */
interface AppStaticFiles {
  /** Folder with the files after the build. */
  readonly dir: string;
  /** What an unknown path gets: the start page or the page `404.html`. */
  readonly notFound?: AppAssetsNotFound;
}
interface AppRuntimeAlternative {
  readonly form: AppForm;
  readonly worker?: AppWorker;
  readonly static?: AppStaticFiles;
}
interface AppComponent {
  /** Name of the container. */
  readonly name: string;
  /** `web` answers requests, `worker` does not. */
  readonly role: AppComponentRole;
  /** Command instead of the one in the image. */
  readonly command?: readonly string[];
  /** Arguments of the command. */
  readonly args?: readonly string[];
  /** Stage of the Dockerfile for this container. */
  readonly target?: string;
  /** Port that the container listens on. */
  readonly port?: number;
  readonly replicas?: number;
  /** The container may write outside its volumes. */
  readonly writableRootFilesystem?: boolean;
  /** Number of the user that runs the process. */
  readonly runAsUser?: number;
  /** How to see that the container works. */
  readonly probes?: AppComponentProbes;
  readonly resources?: AppResources;
  /** Folders that outlive the container. */
  readonly volumes?: readonly AppComponentVolume[];
}
/** `web` answers requests, `worker` does not. */
type AppComponentRole = 'web' | 'worker';
/** How to see that the container works. */
interface AppComponentProbes {
  /** Asked until the container has started. */
  readonly startup?: AppProbe;
  /** Asked before it gets requests. */
  readonly readiness?: AppProbe;
  /** Asked to find out whether it must be restarted. */
  readonly liveness?: AppProbe;
}
/** Asked until the container has started. */
interface AppProbe {
  /** Path that answers with success. */
  readonly http?: string;
  /** Only open a connection to the port. */
  readonly tcp?: true;
  /** Seconds between two tries. */
  readonly periodSeconds?: number;
  /** Seconds until a try has failed. */
  readonly timeoutSeconds?: number;
  /** Seconds before the first try. */
  readonly initialDelaySeconds?: number;
  /** Failed tries in a row that count as a failure. */
  readonly failureThreshold?: number;
}
/** What one copy may use. */
interface AppResources {
  /** Processor time that is kept free for it, such as `250m`. */
  readonly cpu?: string;
  /** Memory that is kept free for it, such as `512Mi`. */
  readonly memory?: string;
  /** Most processor time. */
  readonly cpuLimit?: string;
  /** Most memory. */
  readonly memoryLimit?: string;
}
interface AppComponentVolume {
  /** Name of the volume. */
  readonly name: string;
  /** Where it appears in the container. */
  readonly path: string;
  /** Size, such as `10Gi`. */
  readonly size: string;
  /** Include it in backups. */
  readonly backup?: boolean;
}
/** Short form of the most common needs. */
interface AppDependencies {
  /** A PostgreSQL database. */
  readonly postgres?: AppDependenciesPostgres;
  /** A cache that speaks the Redis protocol. */
  readonly redis?: AppDependenciesRedis;
  /** Buckets for files. */
  readonly objectStorage?: AppDependenciesObjectStorage;
  /** A server for outgoing mail. */
  readonly smtp?: AppDependenciesSmtp;
}
/** A PostgreSQL database. */
interface AppDependenciesPostgres {
  /** Major version. */
  readonly version?: AppDependenciesPostgresVersion;
  /** Also give an address without a pool. */
  readonly directUrl?: boolean;
  /** Extensions. */
  readonly extensions?: readonly string[];
}
/** Major version. */
type AppDependenciesPostgresVersion = '14' | '15' | '16' | '17';
/** A cache that speaks the Redis protocol. */
interface AppDependenciesRedis {
  /** Major version. */
  readonly version?: AppDependenciesRedisVersion;
  /** What is dropped when memory is full. */
  readonly maxmemoryPolicy?: AppDependenciesRedisMaxmemoryPolicy;
  /** Keep the data over a restart. */
  readonly persistence?: boolean;
}
/** Major version. */
type AppDependenciesRedisVersion = '7';
/** What is dropped when memory is full. */
type AppDependenciesRedisMaxmemoryPolicy = 'noeviction' | 'allkeys-lru' | 'volatile-lru' | 'allkeys-lfu' | 'volatile-lfu';
/** Buckets for files. */
interface AppDependenciesObjectStorage {
  /** Names of the buckets. */
  readonly buckets: readonly string[];
  /** Buckets that everybody may read. */
  readonly publicBuckets?: readonly string[];
}
/** A server for outgoing mail. */
interface AppDependenciesSmtp {
  /** The app does not start without it. */
  readonly required?: boolean;
}
interface AppSqlNeed {
  readonly type: 'sql';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
  /** Engines that the app works with, in order of preference. `any` means that it uses no dialect of its own. */
  readonly engines: readonly AppSqlEngine[];
  /** Least version of the engine. */
  readonly version?: string;
  /** Extensions of the engine. */
  readonly extensions?: readonly string[];
  /** Changes of the tables. */
  readonly migrations?: AppSqlMigrations;
}
interface AppFilesNeed {
  readonly type: 'files';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
  /** Everybody may read the files. */
  readonly public?: boolean;
  /** Size of the largest file in MB. */
  readonly maxObjectMb?: number;
}
interface AppKeyValueNeed {
  readonly type: 'keyValue';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
  /** Whether a new value is seen at once (`strong`) or after a while. */
  readonly consistency?: AppKeyValueConsistency;
}
interface AppQueueNeed {
  readonly type: 'queue';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
  /** How often a failed message is tried again. */
  readonly maxRetries?: number;
  /** Keep messages that failed for good. */
  readonly deadLetter?: boolean;
  /** How messages reach an app that is no worker. */
  readonly consumer?: AppQueueConsumer;
}
interface AppStateNeed {
  readonly type: 'state';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
  /** Names of the classes that the module exports. */
  readonly classes: readonly string[];
}
interface AppCacheNeed {
  readonly type: 'cache';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
  /** Protocol that the app speaks. */
  readonly protocol?: AppCacheProtocol;
  /** Least version. */
  readonly version?: string;
}
interface AppVectorsNeed {
  readonly type: 'vectors';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
  /** Length of a vector. */
  readonly dimensions: number;
  /** How two vectors are compared. */
  readonly metric?: AppVectorsMetric;
}
interface AppBrowserNeed {
  readonly type: 'browser';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
}
interface AppStepsNeed {
  readonly type: 'steps';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
  /** Names of the classes that the module exports. */
  readonly classes: readonly string[];
}
interface AppImagesNeed {
  readonly type: 'images';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
}
interface AppOtherAppNeed {
  readonly type: 'app';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
  /** Path of the other app that answers 200 without a sign-in. */
  readonly health?: string;
  /** Entry of the catalogue that is offered first. */
  readonly suggest?: string;
}
interface AppMetricsNeed {
  readonly type: 'metrics';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
}
interface AppOutboundNeed {
  readonly type: 'outbound';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
  /** The hosts. They are shown to the person who installs the app. */
  readonly hosts: readonly AppOutboundHost[];
}
/** One thing that the app needs. */
type AppNeed = AppSqlNeed | AppFilesNeed | AppKeyValueNeed | AppQueueNeed | AppStateNeed | AppCacheNeed | AppVectorsNeed | AppBrowserNeed | AppStepsNeed | AppImagesNeed | AppOtherAppNeed | AppMetricsNeed | AppOutboundNeed;
/** The person may give the address of an own one instead. */
type AppNeedExternal = 'allowed';
/** Engine. */
type AppSqlEngine = 'sqlite' | 'postgres' | 'mysql' | 'any';
/** Changes of the tables. */
interface AppSqlMigrations {
  /** Folder with the migrations, run in the order of their names. */
  readonly dir?: string;
  /** A command that runs the migrations instead, in the container of the app. */
  readonly command?: string;
  /** Migrations that the previous release cannot run with. */
  readonly contract?: readonly string[];
  /** Whether the previous release can run after the command (`expand`) or not (`contract`). */
  readonly commandPhase?: AppSqlMigrationsCommandPhase;
}
/** Whether the previous release can run after the command (`expand`) or not (`contract`). */
type AppSqlMigrationsCommandPhase = 'expand' | 'contract';
/** Whether a new value is seen at once (`strong`) or after a while. */
type AppKeyValueConsistency = 'eventual' | 'strong';
/** How messages reach an app that is no worker. */
interface AppQueueConsumer {
  /** Path that gets the messages. */
  readonly path: string;
}
/** Protocol that the app speaks. */
type AppCacheProtocol = 'redis';
/** How two vectors are compared. */
type AppVectorsMetric = 'cosine' | 'euclidean' | 'dot-product';
type AppOutboundHost = string | AppOutboundHostEntry;
/** Host with its own reason. */
interface AppOutboundHostEntry {
  /** Host. */
  readonly host: string;
  /** What the app does with it. */
  readonly purpose?: string;
}
interface AppSetting {
  /** Name of the setting. */
  readonly name: string;
  /** Keep the value secret. */
  readonly secret?: boolean;
  /** When the app needs it. */
  readonly phase?: AppSettingPhase;
  /** What the setting is for. */
  readonly description?: string;
  /** A fixed value. Never write a secret here. */
  readonly value?: string;
  /** A value of the platform or of a need, such as `${app.url}`. */
  readonly from?: string;
  /** Text with such values inside. */
  readonly template?: string;
  /** Let the platform make the value once. */
  readonly generate?: AppSettingGenerate;
  /** What a value must look like. */
  readonly validate?: AppSettingValidate;
  /** Ask the person who installs the app. */
  readonly prompt?: AppSettingPrompt;
}
/** When the app needs it. */
type AppSettingPhase = 'runtime' | 'build' | 'both';
/** Let the platform make the value once. */
interface AppSettingGenerate {
  /** Kind of the value. */
  readonly kind: AppSettingGenerateKind;
  /** Number of random bytes. */
  readonly bytes?: number;
  /** Number of characters. */
  readonly length?: number;
  /** Characters to choose from. */
  readonly alphabet?: AppSettingGenerateAlphabet;
  /** Kind and format of a pair of keys. */
  readonly keypair?: AppSettingGenerateKeypair;
  /** Whether the value is renewed. */
  readonly rotate?: AppSettingGenerateRotate;
}
/** Kind of the value. */
type AppSettingGenerateKind = 'base64' | 'hex' | 'chars' | 'uuid' | 'keypair';
/** Characters to choose from. */
type AppSettingGenerateAlphabet = 'alnum' | 'alnum-symbols' | 'hex-lower' | 'base64url';
/** Kind and format of a pair of keys. */
interface AppSettingGenerateKeypair {
  /** Kind of the keys. */
  readonly type?: AppSettingGenerateKeypairType;
  /** How the keys are written. */
  readonly format?: AppSettingGenerateKeypairFormat;
  /** Secret of `env` that protects the private key. */
  readonly passwordEnv?: string;
}
/** Kind of the keys. */
type AppSettingGenerateKeypairType = 'ed25519' | 'ec-p256' | 'rsa-2048' | 'rsa-4096';
/** How the keys are written. */
type AppSettingGenerateKeypairFormat = 'pem' | 'base64url-raw' | 'pkcs12';
/** Whether the value is renewed. */
type AppSettingGenerateRotate = 'never';
/** What a value must look like. */
interface AppSettingValidate {
  /** Exact number of characters. */
  readonly length?: number;
  /** Least number of characters. */
  readonly minLength?: number;
  /** Most characters. */
  readonly maxLength?: number;
  /** Regular expression that is found in the value. Write `^` and `$` for the whole value. */
  readonly pattern?: string;
}
/** Ask the person who installs the app. */
interface AppSettingPrompt {
  /** What to enter and where to find it. */
  readonly description: string;
  /** The app does not start without it. */
  readonly required?: boolean;
  /** An example, never a real secret. */
  readonly example?: string;
  /** Settings with the same group are asked for together. */
  readonly group?: string;
}
interface AppJob {
  /** Name of the job. */
  readonly name: string;
  /** When it runs. */
  readonly when: AppJobWhen;
  /** Container whose image and settings it uses. */
  readonly component?: string;
  /** Command to run. */
  readonly command?: readonly string[];
  /** Request to send instead of a command. */
  readonly http?: AppHttpCall;
  /** When it is stopped. */
  readonly timeoutSeconds?: number;
  /** How often it is tried again. */
  readonly retries?: number;
}
/** When it runs. */
type AppJobWhen = 'pre-deploy' | 'first-deploy' | 'post-deploy';
/** A request to the app. */
interface AppHttpCall {
  /** Method of the request. */
  readonly method?: AppHttpCallMethod;
  /** Path of the request. */
  readonly path: string;
  /** Body of the request, sent as JSON. */
  readonly body?: unknown;
  /** Secret of `env` that is sent in `Authorization`. */
  readonly authEnv?: string;
  /** Send the secret as a bearer token or as it is. */
  readonly authScheme?: AppHttpCallAuthScheme;
  /** What counts as success. */
  readonly expect?: AppHttpCallExpect;
}
/** Method of the request. */
type AppHttpCallMethod = 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE';
/** Send the secret as a bearer token or as it is. */
type AppHttpCallAuthScheme = 'bearer' | 'raw';
/** What counts as success. */
interface AppHttpCallExpect {
  readonly status?: readonly number[];
}
interface AppSchedule {
  /** Name of the schedule. */
  readonly name: string;
  /** Five fields: minute, hour, day, month, weekday. */
  readonly schedule: string;
  /** Container whose image and settings it uses. */
  readonly component?: string;
  /** Command to run. */
  readonly command?: readonly string[];
  /** Request to send instead of a command. */
  readonly http?: AppHttpCall;
  /** When it is stopped. */
  readonly timeoutSeconds?: number;
  /** Whether a run may start while the last one is still running. */
  readonly concurrency?: AppScheduleConcurrency;
  /** Whether the schedule runs. On unless switched off. */
  readonly enabled?: boolean;
}
/** Whether a run may start while the last one is still running. */
type AppScheduleConcurrency = 'forbid' | 'allow';
/** How the app learns its address. */
interface AppDomains {
  /** Container that people reach. */
  readonly primaryComponent?: string;
  /** Settings that hold the public address. */
  readonly publicUrlEnv?: readonly string[];
  /** What a new address needs. */
  readonly onChange?: AppDomainsOnChange;
  /** The app calls itself by its public address. */
  readonly needsHairpin?: boolean;
}
/** What a new address needs. */
type AppDomainsOnChange = 'restart' | 'rebuild';
/** Who may open the app. A proposal: the person decides. */
interface AppAccess {
  /** Who may open the app. */
  readonly default?: AppAccessDefault;
  /** Paths that need no sign-in. */
  readonly publicRoutes?: readonly AppAccessPublicRoute[];
  /** Roles besides `user` and `admin`. */
  readonly roles?: readonly AppAccessRole[];
  /** How the app learns who the person is. */
  readonly signIn?: AppAccessSignIn;
  /** Other sites whose pages may call the app. */
  readonly foreignOrigins?: readonly string[];
  /** Who answers the question of a browser before a request from another site. */
  readonly cors?: AppAccessCors;
  /** Other sites that may show the app in a frame. */
  readonly frameable?: readonly string[];
  /** Whether other sites may load files of the app. */
  readonly resourcePolicy?: AppAccessResourcePolicy;
  /** Administrators of the workspace may open the app without being asked for a reason. */
  readonly adminsMayOpen?: boolean;
}
/** Who may open the app. */
type AppAccessDefault = 'members' | 'invited' | 'signed-in' | 'public';
interface AppAccessPublicRoute {
  /** An exact path, or everything below one when it ends with `/*`. */
  readonly path: string;
  /** Methods that are public. Without it `GET` and `HEAD`. */
  readonly methods?: readonly AppAccessPublicRouteMethod[];
  /** For other systems. No session is looked at, the app checks the caller itself. */
  readonly tokenOnly?: boolean;
}
/** Method. */
type AppAccessPublicRouteMethod = 'GET' | 'HEAD' | 'POST' | 'PUT' | 'PATCH' | 'DELETE' | 'OPTIONS';
interface AppAccessRole {
  /** Name of the role. */
  readonly name: string;
  /** What it allows. */
  readonly description: string;
}
/** How the app learns who the person is. */
interface AppAccessSignIn {
  /** A signed token, named header fields, OpenID Connect, or accounts of its own. */
  readonly mode?: AppAccessSignInMode;
  /** Names of the header fields for the mode `headers`. */
  readonly headers?: AppAccessSignInHeaders;
  /** Settings for the mode `oidc`. */
  readonly oidc?: AppAccessSignInOidc;
}
/** A signed token, named header fields, OpenID Connect, or accounts of its own. */
type AppAccessSignInMode = 'identity' | 'headers' | 'oidc' | 'own';
/** Names of the header fields for the mode `headers`. */
interface AppAccessSignInHeaders {
  /** Field with the id of the person. */
  readonly user: string;
  /** Field with the mail address. */
  readonly email?: string;
  /** Field with the name. */
  readonly name?: string;
  /** Field with the roles. */
  readonly roles?: string;
}
/** Settings for the mode `oidc`. */
interface AppAccessSignInOidc {
  /** Names of the settings that the app reads. */
  readonly env: AppAccessSignInOidcEnv;
}
/** Names of the settings that the app reads. */
interface AppAccessSignInOidcEnv {
  /** Address of the issuer. */
  readonly issuer: string;
  /** Id of the client. */
  readonly clientId: string;
  /** Secret of the client. */
  readonly clientSecret: string;
  /** Path that the person returns to. */
  readonly redirectPath?: string;
}
/** Who answers the question of a browser before a request from another site. */
type AppAccessCors = 'gateway' | 'app';
/** Whether other sites may load files of the app. */
type AppAccessResourcePolicy = 'same-origin' | 'cross-origin';
/** Models that the app uses. */
interface AppAi {
  /** Classes of models. The person chooses the model. */
  readonly classes?: readonly AppAiClass[];
  /** A suggestion. The person sets the real limit. */
  readonly suggestedMonthlyLimit?: AppAiSuggestedMonthlyLimit;
}
interface AppAiClass {
  /** Class of the model. */
  readonly name: AppAiClassName;
  /** What the app does with it. */
  readonly purpose?: string;
  /** The app does not work without it. */
  readonly required?: boolean;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
}
/** Class of the model. */
type AppAiClassName = 'chat' | 'fast' | 'reasoning' | 'embeddings' | 'speech-to-text' | 'text-to-speech' | 'image';
/** A suggestion. The person sets the real limit. */
interface AppAiSuggestedMonthlyLimit {
  /** Amount for one month. */
  readonly amount: number;
  /** Currency, such as `USD`. */
  readonly currency: string;
}
interface AppConnection {
  /** The other service. */
  readonly provider: string;
  /** What the app may do there. */
  readonly scopes?: readonly string[];
  /** Act for the person or for the app itself. */
  readonly as?: AppConnectionAs;
  /** What the app does with it. */
  readonly purpose?: string;
  /** The app works without it. */
  readonly optional?: boolean;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
}
/** Act for the person or for the app itself. */
type AppConnectionAs = 'person' | 'app';
/** What agents can do with the app. */
interface AppTools {
  /** Description of the interface as OpenAPI. */
  readonly openapi?: string;
  /** Operations that become tools. Without it all. */
  readonly include?: readonly string[];
  /** Path of the MCP server in the app. */
  readonly mcp?: string;
  /** Offer the tools on the command line too. */
  readonly cli?: boolean;
}
/** Events between apps. */
interface AppEvents {
  /** Events that the app sends. */
  readonly emits?: readonly AppEventsEmit[];
  /** Events that the app wants to get. */
  readonly listens?: readonly AppEventsListen[];
}
interface AppEventsEmit {
  /** Name of the event. */
  readonly name: string;
  /** JSON Schema of its data. */
  readonly schema?: string;
}
interface AppEventsListen {
  /** Name of the event. */
  readonly name: string;
  /** Path that gets the event. */
  readonly path: string;
}
/** Mail of the app. */
interface AppMail {
  /** The app sends mail. */
  readonly sends?: boolean;
  /** The app gets mail. */
  readonly receives?: AppMailReceives;
}
/** The app gets mail. */
interface AppMailReceives {
  /** Path that gets the mail. */
  readonly path: string;
}
/** The app in a window of its own. */
interface AppDesktop {
  /** Square PNG with 1024 pixels. */
  readonly icon?: string;
  /** The first window. */
  readonly window?: AppDesktopWindow;
  /** What the app may do on the computer. The person is asked at first use. */
  readonly abilities?: readonly AppDesktopAbility[];
  /** Keys that work in every program. */
  readonly shortcuts?: readonly AppDesktopShortcut[];
  /** The app on this computer, without a server. */
  readonly local?: AppDesktopLocal;
}
/** The first window. */
interface AppDesktopWindow {
  /** Width. */
  readonly width?: number;
  /** Height. */
  readonly height?: number;
  /** Least width. */
  readonly minWidth?: number;
  /** Least height. */
  readonly minHeight?: number;
  /** Look of the title bar. */
  readonly titleBar?: AppDesktopWindowTitleBar;
}
/** Look of the title bar. */
type AppDesktopWindowTitleBar = 'normal' | 'compact';
/** Ability. */
type AppDesktopAbility = 'notifications' | 'files.open' | 'files.save' | 'clipboard.write' | 'shortcut' | 'autostart' | 'microphone.transcribe' | 'system-audio.transcribe' | 'microphone.record' | 'system-audio.record' | 'insert-text' | 'window' | 'open-link';
interface AppDesktopShortcut {
  /** Name of the shortcut in the code. */
  readonly id: string;
  /** Keys, such as `Ctrl+Shift+Space`. The person may change them. */
  readonly default: string;
  /** What it does. */
  readonly description: string;
}
/** The app on this computer, without a server. */
interface AppDesktopLocal {
  /** The app can run on this computer. */
  readonly supported?: boolean;
  /** Where its data is kept. */
  readonly data?: AppDesktopLocalData;
}
/** Where its data is kept. */
type AppDesktopLocalData = 'local';
/** How the app is presented in a catalogue. */
interface AppCatalog {
  /** One sentence about the app. */
  readonly summary: string;
  /** Markdown file with the long text. */
  readonly description?: string;
  /** Where people find the app. */
  readonly categories?: readonly string[];
  /** Pictures of the app. */
  readonly screenshots?: readonly string[];
  /** Website of the app. */
  readonly homepage?: string;
  /** Where people get help: an address or a mail address. */
  readonly support?: string;
  /** List of changes: a file or an address. */
  readonly changelog?: string;
  /** What happens with personal data: a file or an address. */
  readonly privacy?: string;
  /** The texts in other languages, by language such as `de`. */
  readonly translations?: {
    readonly [name: string]: AppCatalogTranslation;
  };
}
interface AppCatalogTranslation {
  /** One sentence about the app. */
  readonly summary?: string;
  /** Markdown file with the long text. */
  readonly description?: string;
}
/** What is different on one kind of target. */
interface AppTargets {
  /** An edge cloud. */
  readonly 'edge-cloud'?: AppTarget;
  /** A cluster. */
  readonly kubernetes?: AppTarget;
  /** A server. */
  readonly node?: AppTarget;
  /** This computer. */
  readonly local?: AppTarget;
}
/** An edge cloud. */
interface AppTarget {
  /** False when the app cannot run there. */
  readonly supported?: boolean;
  /** Why not, for the person who chooses a target. */
  readonly reason?: string;
  /** Another form there. */
  readonly runtime?: AppRuntime;
  /** Another build there. */
  readonly build?: AppBuild;
  /** Other engines there. */
  readonly needs?: readonly AppTargetNeed[];
  /** Other resources and copies there. */
  readonly components?: readonly AppTargetComponent[];
}
interface AppTargetNeed {
  /** Name of the entry that is changed. */
  readonly name: string;
  /** Engines in order of preference. */
  readonly engines: readonly AppSqlEngine[];
}
interface AppTargetComponent {
  /** Name of the entry that is changed. */
  readonly name: string;
  readonly resources?: AppResources;
  readonly replicas?: number;
}
interface AppEnvironment {
  /** Other values there. */
  readonly env?: readonly AppSetting[];
  /** Who may open the app there. */
  readonly access?: AppEnvironmentAccess;
  /** Other resources there. */
  readonly components?: readonly AppEnvironmentComponent[];
  /** Schedules that are on or off there. */
  readonly cron?: readonly AppEnvironmentSchedule[];
}
/** Who may open the app there. */
interface AppEnvironmentAccess {
  /** Only narrower than in the document. */
  readonly default?: AppAccessDefault;
}
interface AppEnvironmentComponent {
  /** Name of the entry that is changed. */
  readonly name: string;
  readonly resources?: AppResources;
}
interface AppEnvironmentSchedule {
  /** Name of the entry that is changed. */
  readonly name: string;
  /** Whether the schedule runs. */
  readonly enabled: boolean;
}
interface AppSmoke {
  /** Name of the test. */
  readonly name: string;
  /** The request. */
  readonly http: AppSmokeHttp;
  /** Container to ask. */
  readonly component?: string;
  /** What counts as success. */
  readonly expect?: AppSmokeExpect;
  /** Test each release or the first one only. */
  readonly when?: AppSmokeWhen;
}
/** The request. */
interface AppSmokeHttp {
  /** Method of the request. */
  readonly method?: AppSmokeHttpMethod;
  /** Path of the request. */
  readonly path: string;
  /** Body of the request, sent as JSON. */
  readonly body?: unknown;
}
/** Method of the request. */
type AppSmokeHttpMethod = 'GET' | 'HEAD' | 'POST';
/** What counts as success. */
interface AppSmokeExpect {
  readonly status?: readonly number[];
  /** Texts that must be in the answer. */
  readonly bodyContains?: readonly string[];
  /** Texts that must not be in the answer. */
  readonly bodyNotContains?: readonly string[];
  /** Most milliseconds until the answer. */
  readonly maxLatencyMs?: number;
}
/** Test each release or the first one only. */
type AppSmokeWhen = 'always' | 'first-deploy';
interface AppCheck {
  /** Name of the check. */
  readonly name: string;
  /** Command to run. */
  readonly command: string;
  /** A change that fails is not merged. */
  readonly required?: boolean;
  /** When it is stopped. */
  readonly timeoutSeconds?: number;
}
/** Rules for agents that change the code. */
interface AppAgents {
  /** Files with instructions for them. */
  readonly instructionFiles?: readonly string[];
  /** Most changed lines in one change. */
  readonly maxPullRequestChangedLines?: number;
  /** Most changed files in one change. */
  readonly maxPullRequestChangedFiles?: number;
  /** Files whose change a person must merge. */
  readonly requireHumanMergePaths?: readonly string[];
}
/** Take over changes of the project it comes from. */
interface AppUpstreamSync {
  /** Whether it is on. */
  readonly enabled?: boolean;
  /** Five fields: minute, hour, day, month, weekday. */
  readonly schedule?: string;
  /** How changes are taken over. */
  readonly mode?: AppUpstreamSyncMode;
  /** Branch to follow. */
  readonly branch?: string;
}
/** How changes are taken over. */
type AppUpstreamSyncMode = 'merge';
/** Offer own changes to the project it comes from. */
interface AppUpstreamPullRequests {
  /** Whether it is on. */
  readonly enabled?: boolean;
  /** A person must agree first. */
  readonly requireApproval?: boolean;
  /** Most open offers at a time. */
  readonly maxOpen?: number;
}
/** How the app is set up. */
interface AppProvisioning {
  /** Set it up again when the document changes. */
  readonly autoReprovision?: boolean;
}
/**
 * The document with its types. The notes of its author and keys for other readers are left out, so that nothing can act
 * on them. Undefined if a value has a wrong form or the version is newer than this package: `checkDocument` says what it
 * is. Other mistakes do not matter here, so check the document first. The document of `resolveDocument` can be read in
 * the same way.
 */
export declare function readDocument(document: unknown): AppDocument | undefined;
type RightKind = 'access' | 'admins_may_open' | 'sign_in' | 'public_route' | 'public_files' | 'token_route' | 'foreign_origin' | 'frame_origin' | 'cross_origin' | 'app_cors' | 'model' | 'connection' | 'app_connection' | 'ability' | 'host' | 'browser' | 'event' | 'sends_mail' | 'receives_mail' | 'tools' | 'tool_server';
/** Something that an app asks for and a person gives. It is plain data that can be stored as JSON. */
interface Right {
  readonly kind: RightKind;
  /** The level, path, need, bucket, origin, class, other service, ability, host or event. */
  readonly name?: string;
  /** Methods of a route, scopes of a connection, or names of tools. Tools without it are all tools of the app. */
  readonly values?: readonly string[];
  /** What the author of the document says about it. */
  readonly purposes?: readonly string[];
}
/** Only what is `added` or `wider` needs a person. */
type RightChange = 'added' | 'wider' | 'narrower' | 'removed' | 'same';
interface RightLine {
  readonly change: RightChange;
  /** What the document asks for. For `removed` what was given. */
  readonly right: Right;
  /** What was given in its place, when the change is `wider` or `narrower`. */
  readonly before?: readonly Right[];
  /** The right in an English sentence. */
  readonly sentence: string;
}
/** A right in an English sentence. A product may have its own in other languages. */
export declare function describeRight({ kind, name, values }: Right): string;
/**
 * What a document asks for in one place, with the rights that every app has without asking for less. Check the document
 * first: what is wrong is left out here. The order is always the same, and each kind and name is there once.
 */
export declare function rightsOf(document: unknown, place?: AppPlace): Right[];
/**
 * Compare what a document asks for with what was given. Leave out `given` for a new app: it has only what an empty
 * document asks for. A yes to a line counts for its right with these values and reasons, see `keepRights`.
 */
export declare function compareRights(given: readonly Right[] | undefined, wanted: readonly Right[]): RightLine[];
/**
 * What counts now. A right that became narrower or is gone does so at once. Of one that is new or wider only what was
 * given already, until `accepted` has exactly the right of its line. Who may open the app stays as it was decided, also
 * if the document asks for fewer people now.
 */
export declare function keepRights(given: readonly Right[] | undefined, wanted: readonly Right[], accepted?: readonly Right[]): Right[];
/**
 * The rights that a preview may have whose source nobody vouches for: no connections, and nothing that the app does in
 * its own name.
 */
export declare const previewRights: (rights: readonly Right[]) => Right[];
/**
 * A digest of rights, to bind a yes to exactly what a person saw. Take the rights of the lines that need a person. The
 * order does not matter.
 */
export declare function hashRights(rights: readonly Right[]): Promise<string>;
/** The JSON Schema of the document, for editors and for other checks. */
export declare const appDocumentSchema: Readonly<Record<string, unknown>>;
/** The version that a document states. Undefined when the statement is no version. */
export declare function appSpecVersionOf(document: unknown): number | undefined;
/**
 * The environments of a document with their names, in the order of the names. A key that starts with `x-` is a note of
 * the author. Nobody has checked it and nothing may act on it, so it is left out. Check the document first.
 */
export declare function environmentsOf(document: unknown): (readonly [name: string, environment: Record<string, unknown>])[];
/**
 * Whether a setting of `env` is a secret. A generated value always is, so never read the field `secret` alone. If that
 * field is not a plain `false`, the setting counts as a secret.
 */
export declare function isSecretSetting(setting: unknown): boolean;
export type { AppAccess, AppAccessCors, AppAccessDefault, AppAccessPublicRoute, AppAccessPublicRouteMethod, AppAccessResourcePolicy, AppAccessRole, AppAccessSignIn, AppAccessSignInHeaders, AppAccessSignInMode, AppAccessSignInOidc, AppAccessSignInOidcEnv, AppAgents, AppAi, AppAiClass, AppAiClassName, AppAiSuggestedMonthlyLimit, AppAssets, AppAssetsNotFound, AppBlueprint, AppBrowserNeed, AppBuild, AppBuildArg, AppBuildResources, AppBuildService, AppBuildServiceSetting, AppBuildStrategy, AppCacheNeed, AppCacheProtocol, AppCatalog, AppCatalogTranslation, AppCheck, AppComponent, AppComponentProbes, AppComponentRole, AppComponentVolume, AppConnection, AppConnectionAs, AppDependencies, AppDependenciesObjectStorage, AppDependenciesPostgres, AppDependenciesPostgresVersion, AppDependenciesRedis, AppDependenciesRedisMaxmemoryPolicy, AppDependenciesRedisVersion, AppDependenciesSmtp, AppDesktop, AppDesktopAbility, AppDesktopLocal, AppDesktopLocalData, AppDesktopShortcut, AppDesktopWindow, AppDesktopWindowTitleBar, AppDisplay, AppDocument, AppDomains, AppDomainsOnChange, AppEnvironment, AppEnvironmentAccess, AppEnvironmentComponent, AppEnvironmentSchedule, AppEvents, AppEventsEmit, AppEventsListen, AppFacts, AppFilesNeed, AppForm, AppHttpCall, AppHttpCallAuthScheme, AppHttpCallExpect, AppHttpCallMethod, AppImagesNeed, AppIssue, AppIssueCode, AppIssueLevel, AppJob, AppJobWhen, AppKeyValueConsistency, AppKeyValueNeed, AppLicense, AppLicenseClass, AppLicenseSource, AppMail, AppMailReceives, AppMetricsNeed, AppNeed, AppNeedExternal, AppOrigins, AppOtherAppNeed, AppOutboundHost, AppOutboundHostEntry, AppOutboundNeed, AppPlace, AppProbe, AppProvisioning, AppQueueConsumer, AppQueueNeed, AppResources, AppRight, AppRule, AppRuntime, AppRuntimeAlternative, AppSchedule, AppScheduleConcurrency, AppSetting, AppSettingGenerate, AppSettingGenerateAlphabet, AppSettingGenerateKeypair, AppSettingGenerateKeypairFormat, AppSettingGenerateKeypairType, AppSettingGenerateKind, AppSettingGenerateRotate, AppSettingPhase, AppSettingPrompt, AppSettingValidate, AppSmoke, AppSmokeExpect, AppSmokeHttp, AppSmokeHttpMethod, AppSmokeWhen, AppSource, AppSourceRelation, AppSourceUpstream, AppSpec, AppSqlEngine, AppSqlMigrations, AppSqlMigrationsCommandPhase, AppSqlNeed, AppStateNeed, AppStaticFiles, AppStepsNeed, AppTarget, AppTargetComponent, AppTargetNeed, AppTargets, AppTools, AppUpstreamPullRequests, AppUpstreamSync, AppUpstreamSyncMode, AppVectorsMetric, AppVectorsNeed, AppWorker, AppWorkerLimits, ResolvedDocument, Right, RightChange, RightKind, RightLine };
```

## dist/index.d.ts

```ts
type AppIssueLevel = 'error' | 'warning' | 'info';
type AppIssueCode = 'required' | 'invalid_type' | 'invalid_enum' | 'out_of_range' | 'pattern' | 'path_outside_repository' | 'unknown_field' | 'unknown_field_newer_version' | 'override_not_allowed' | 'needs_spec_version_2' | 'newer_version_not_effective' | 'web_component_needs_port' | 'worker_port_forbidden' | 'worker_probe_without_port' | 'strategy_requires_components' | 'components_require_strategy' | 'primary_component_invalid' | 'duplicate_name' | 'env_source_count' | 'literal_secret_value' | 'generated_not_secret' | 'literal_secret_in_build_args' | 'prompt_example_secret' | 'upstream_pr_approval_required' | 'upstream_forbidden_for_link' | 'upstream_sync_requires_upstream' | 'upstream_prs_require_fork' | 'component_ref_unknown' | 'http_job_requires_web_component' | 'limit_below_request' | 'volume_replicas' | 'image_not_pinned' | 'advisory_check' | 'schedule_too_frequent' | 'cron_invalid' | 'reserved_env_name' | 'license_declared_mismatch' | 'keypair_format_unsupported' | 'keypair_password_invalid' | 'sourceOfferMissing' | 'public_bucket_undeclared' | 'blueprint_repo_outside_org' | 'exactly_one_of' | 'reference_syntax' | 'reference_unresolved' | 'secret_reference_not_secret' | 'phase_mismatch' | 'template_cycle' | 'template_too_deep' | 'generate_validate_conflict' | 'pattern_unsupported' | 'secret_build_arg' | 'auth_env_not_secret' | 'form_forbids_field' | 'public_route_too_wide' | 'public_access_proposed' | 'purpose_missing' | 'secret_in_document' | 'reserved_name' | 'need_declared_twice' | 'environment_wider_access' | 'category_unknown' | 'override_unknown_name' | 'environment_shows_secret' | 'target_excluded' | 'form_unavailable' | 'sql_engine_unavailable' | 'settled_engine_unavailable' | 'need_unavailable' | 'need_option_missing' | 'sqlite_one_copy' | 'sign_in_mode_unavailable' | 'limit_above_target' | 'service_unavailable' | 'rights_waiting' | 'preview_rights_withheld' | 'file_too_large' | 'yaml_syntax' | 'duplicate_key' | 'yaml_alias_limit';
/** One thing to know about a document. It never repeats a value of the document. */
interface AppIssue {
  readonly code: AppIssueCode;
  /** Number of the rule, when the code stands for one. */
  readonly rule?: string;
  readonly level: AppIssueLevel;
  /** JSON Pointer to the place. A missing field is named by the place where it belongs. */
  readonly path: string;
  readonly params: Readonly<Record<string, string | number>>;
  /** One change that settles the issue: write this value at this place. */
  readonly fix?: {
    readonly path: string;
    readonly value: string | number | boolean;
  };
}
/** What a code means. The sentence has the parameters in braces. */
interface AppRule {
  readonly code: AppIssueCode;
  readonly rule?: string;
  readonly level: AppIssueLevel;
  readonly parameters: readonly string[];
  readonly message: string;
  /** A second sentence, used when its parameters are there. */
  readonly hint?: string;
}
/** The newest version of the format that this package knows. */
export declare const newestAppSpecVersion: number;
/** Every code with its level and sentence. A code never changes its meaning. */
export declare const appRules: readonly AppRule[];
/** An issue with the rule and the level of its code, for a package that checks more than the document. */
export declare function issueOf(code: AppIssueCode, path: string, params?: AppIssue['params'], fix?: AppIssue['fix'], level?: AppIssueLevel): AppIssue;
/** The English sentence of an issue. A product may have its own in other languages. */
export declare function describeIssue(issue: AppIssue): string;
/** Errors first, then by place, then by code. Entries of a list follow their position. */
export declare function compareIssues(a: AppIssue, b: AppIssue): number;
/** The categories in which people find an app. */
export declare const appCategories: readonly string[];
/** Something that the app may use and that a person is asked for. */
type AppRight = 'model' | 'connection' | 'host';
interface AccessFacts {
  /** Whether a right has a description that a person can read, so that the document needs none. */
  readonly hasDescription?: (right: AppRight, name: string) => boolean;
}
/** Where an app runs. A place that the document says nothing about changes nothing. */
interface AppPlace {
  /** Kind of the target, such as `node`. */
  readonly target?: string;
  /** Name of the environment, such as `staging`. */
  readonly environment?: string;
}
/** Places in a resolved document that come from another place of the original, as JSON Pointers. */
type AppOrigins = Readonly<Record<string, string>>;
interface ResolvedDocument {
  /** The document with all changes in it, and without the blocks `targets` and `environments`. */
  readonly document: unknown;
  readonly origins: AppOrigins;
}
/**
 * The document as it is for one place: first with the changes for the target, then with those for the environment, which
 * have the last word. A block keeps the fields that a change does not name. In `env`, `build.args` and `build.services`
 * an entry replaces the one with its name, or comes at the end. Only `runtime` is replaced as a whole. A setting that is
 * a secret in the document stays one.
 *
 * Check the document first, this function does not look for mistakes. Nothing is changed in the given document.
 *
 * A document of version 1 has no changes and comes back as it is.
 */
export declare function resolveDocument(document: unknown, place: AppPlace): ResolvedDocument;
/** The place in the original document for a place in the resolved one. */
export declare function originOf(origins: AppOrigins, path: string): string;
/**
 * What only the caller can know. A rule whose fact is missing is left out. With a `target` or an `environment` the
 * document is judged as it is there, and without both as it stands.
 */
interface AppFacts extends AccessFacts, AppPlace {
  /** Whether everybody can read the repository with the app's source code. */
  readonly repositoryIsPublic?: boolean;
  /** Class of a licence by its SPDX expression, such as `green`. Undefined when it is not known. */
  readonly licenseClass?: (spdx: string) => string | undefined;
  /** Whether a text looks like a real secret. */
  readonly looksSecret?: (text: string) => boolean;
  /** Whether an image without a digest is an error instead of a warning. */
  readonly requirePinnedImage?: boolean;
  /**
   * Whether a regular expression is found in a text. Undefined when the expression cannot be read. Use an engine that
   * always ends in good time, because the document says what it has to look for.
   */
  readonly matchesPattern?: (pattern: string, text: string) => boolean | undefined;
}
/**
 * Check a document that a YAML or JSON parser has read. It runs nothing, reads nothing else and changes nothing.
 * The issues come sorted: errors first, then by place, then by code. A document that is nested too deeply gets only
 * one issue. Only the first 200 issues name a similar field.
 *
 * Some rules need to know more than the document. Give what you know in `facts`. The changes for a target or an
 * environment can make a document wrong that is correct without them, so check it once for each place where the app runs.
 */
export declare function checkDocument(document: unknown, facts?: AppFacts): AppIssue[];
/** Describes one app: how it is built, how it runs, what it needs and who may open it. */
interface AppDocument {
  /** Version of the file around the app. */
  readonly version?: unknown;
  /** Always `app`. */
  readonly kind?: 'app';
  /** Name of the app. */
  readonly name?: string;
  /** Title of the app. */
  readonly title?: string;
  /** The app. */
  readonly spec: AppSpec;
}
/** The app. */
interface AppSpec {
  /** Always `app`. */
  readonly kind?: 'app';
  /** Version of this format. Without it the document has version 1. */
  readonly appSpecVersion?: number;
  /** Where the code comes from. */
  readonly source?: AppSource;
  /** The template that the document was made from. */
  readonly blueprint?: AppBlueprint;
  /** The licence of the code. */
  readonly license?: AppLicense;
  /** How the app is shown. */
  readonly display?: AppDisplay;
  readonly build?: AppBuild;
  readonly runtime?: AppRuntime;
  /** Containers of the app. */
  readonly components?: readonly AppComponent[];
  /** Short form of the most common needs. */
  readonly dependencies?: AppDependencies;
  /** Everything that the app needs around it. */
  readonly needs?: readonly AppNeed[];
  /** Settings of the app. */
  readonly env?: readonly AppSetting[];
  /** Work around a release. */
  readonly jobs?: readonly AppJob[];
  /** Work on a schedule. */
  readonly cron?: readonly AppSchedule[];
  /** How the app learns its address. */
  readonly domains?: AppDomains;
  /** Who may open the app. A proposal: the person decides. */
  readonly access?: AppAccess;
  /** Models that the app uses. */
  readonly ai?: AppAi;
  /** Accounts at other services that the app acts with. */
  readonly connections?: readonly AppConnection[];
  /** What agents can do with the app. */
  readonly tools?: AppTools;
  /** Events between apps. */
  readonly events?: AppEvents;
  /** Mail of the app. */
  readonly mail?: AppMail;
  /** The app in a window of its own. */
  readonly desktop?: AppDesktop;
  /** How the app is presented in a catalogue. */
  readonly catalog?: AppCatalog;
  /** What is different on one kind of target. */
  readonly targets?: AppTargets;
  /** What is different in one environment, by its name. */
  readonly environments?: {
    readonly [name: string]: AppEnvironment;
  };
  /** Requests that must succeed before a release goes live. */
  readonly smoke?: readonly AppSmoke[];
  /** Commands that a change must pass. */
  readonly checks?: readonly AppCheck[];
  /** Rules for agents that change the code. */
  readonly agents?: AppAgents;
  /** Take over changes of the project it comes from. */
  readonly upstreamSync?: AppUpstreamSync;
  /** Offer own changes to the project it comes from. */
  readonly upstreamPullRequests?: AppUpstreamPullRequests;
  /** How the app is set up. */
  readonly provisioning?: AppProvisioning;
}
/** Where the code comes from. */
interface AppSource {
  /** How this repository relates to the project it comes from. */
  readonly relation: AppSourceRelation;
  /** The project it comes from. */
  readonly upstream?: AppSourceUpstream;
  /** Branch to deploy. */
  readonly branch?: string;
}
/** How this repository relates to the project it comes from. */
type AppSourceRelation = 'fork' | 'private-copy' | 'link';
/** The project it comes from. */
interface AppSourceUpstream {
  /** Owner and name. */
  readonly repo: string;
  /** Main branch of that project. */
  readonly defaultBranch?: string;
}
/** The template that the document was made from. */
interface AppBlueprint {
  /** Id of the template. */
  readonly id: string;
  /** Version of the template. */
  readonly version: string;
  /** Repository of the template. */
  readonly repo: string;
  /** Commit of the template. */
  readonly sha: string;
}
/** The licence of the code. */
interface AppLicense {
  /** Expression in the notation of SPDX. */
  readonly spdx?: string;
  /** What the licence allows. */
  readonly class?: AppLicenseClass;
  /** Where the statement comes from. */
  readonly source?: AppLicenseSource;
  /** Text to show with the app. */
  readonly notice?: string;
  /** Address of the source code. */
  readonly sourceOfferUrl?: string;
}
/** What the licence allows. */
type AppLicenseClass = 'green' | 'amber' | 'red' | 'unknown';
/** Where the statement comes from. */
type AppLicenseSource = 'detected' | 'blueprint' | 'user';
/** How the app is shown. */
interface AppDisplay {
  /** Name for people. */
  readonly name?: string;
  /** Files that no automatic change may touch. */
  readonly protectedPaths?: readonly string[];
}
/** How the app is built. */
interface AppBuild {
  /** Where the build comes from. `auto` finds it out, `none` builds nothing. */
  readonly strategy?: AppBuildStrategy;
  /** The command that builds the app, run in the folder of the repository. */
  readonly command?: string;
  /** The Dockerfile. */
  readonly dockerfile?: string;
  /** The folder that the build can see. */
  readonly context?: string;
  /** The stage of the Dockerfile to build. */
  readonly target?: string;
  /** A finished image to use instead of a build. */
  readonly image?: string;
  /** Values given to the build. They end up in the image, so none may be secret. */
  readonly args?: readonly AppBuildArg[];
  /** Services that run beside the build only. */
  readonly services?: readonly AppBuildService[];
  /** What the build may use. */
  readonly resources?: AppBuildResources;
}
/** Where the build comes from. `auto` finds it out, `none` builds nothing. */
type AppBuildStrategy = 'dockerfile' | 'image' | 'auto' | 'none';
interface AppBuildArg {
  /** Name of the build argument. */
  readonly name: string;
  /** A fixed value. */
  readonly value?: string;
  /** Take the value of this entry of `env`. */
  readonly fromEnv?: string;
}
interface AppBuildService {
  /** Host name of the service during the build. */
  readonly name: string;
  /** Image of the service. */
  readonly image: string;
  /** Port of the service. */
  readonly port?: number;
  /** Settings of the service. */
  readonly env?: readonly AppBuildServiceSetting[];
}
interface AppBuildServiceSetting {
  /** Name of the setting. */
  readonly name: string;
  /** Value of the setting. */
  readonly value: string;
}
/** What the build may use. */
interface AppBuildResources {
  /** Number of processors. */
  readonly cpu?: number;
  /** Memory, such as `4Gi`. */
  readonly memory?: string;
  /** When the build is stopped. */
  readonly timeoutMinutes?: number;
}
/** The form in which the app runs. */
interface AppRuntime {
  readonly form?: AppForm;
  readonly worker?: AppWorker;
  readonly static?: AppStaticFiles;
  /** Other forms of the same app, in order of preference. A target takes the first one that it supports. */
  readonly alternatives?: readonly AppRuntimeAlternative[];
}
/** The form in which the app runs. */
type AppForm = 'container' | 'worker' | 'static';
/** A JavaScript module that answers requests. */
interface AppWorker {
  /** The module after the build. It exports a `fetch` handler. */
  readonly entry: string;
  readonly assets?: AppAssets;
  /** The date that fixes the behaviour of the runtime, such as `2026-01-31`. Never moved by itself. */
  readonly compatibilityDate: string;
  /** Offer the modules of Node.js. On unless switched off. */
  readonly nodeCompatibility?: boolean;
  /** What one request may use. Compared with the target. */
  readonly limits?: AppWorkerLimits;
}
/** Files that are served without starting the app. */
interface AppAssets {
  /** Folder with the files after the build. */
  readonly dir: string;
  /** What an unknown path gets: the start page, the page `404.html`, or nothing so that the app decides. */
  readonly notFound?: AppAssetsNotFound;
  /** Paths that always start the worker, also where a file exists. */
  readonly runWorkerFirst?: readonly string[];
}
/** What an unknown path gets: the start page, the page `404.html`, or nothing so that the app decides. */
type AppAssetsNotFound = 'index' | '404' | 'none';
/** What one request may use. Compared with the target. */
interface AppWorkerLimits {
  /** Milliseconds of processor time. */
  readonly cpuMs?: number;
  /** Memory, such as `128Mi`. */
  readonly memory?: string;
}
/** Files only, no code at run time. */
interface AppStaticFiles {
  /** Folder with the files after the build. */
  readonly dir: string;
  /** What an unknown path gets: the start page or the page `404.html`. */
  readonly notFound?: AppAssetsNotFound;
}
interface AppRuntimeAlternative {
  readonly form: AppForm;
  readonly worker?: AppWorker;
  readonly static?: AppStaticFiles;
}
interface AppComponent {
  /** Name of the container. */
  readonly name: string;
  /** `web` answers requests, `worker` does not. */
  readonly role: AppComponentRole;
  /** Command instead of the one in the image. */
  readonly command?: readonly string[];
  /** Arguments of the command. */
  readonly args?: readonly string[];
  /** Stage of the Dockerfile for this container. */
  readonly target?: string;
  /** Port that the container listens on. */
  readonly port?: number;
  readonly replicas?: number;
  /** The container may write outside its volumes. */
  readonly writableRootFilesystem?: boolean;
  /** Number of the user that runs the process. */
  readonly runAsUser?: number;
  /** How to see that the container works. */
  readonly probes?: AppComponentProbes;
  readonly resources?: AppResources;
  /** Folders that outlive the container. */
  readonly volumes?: readonly AppComponentVolume[];
}
/** `web` answers requests, `worker` does not. */
type AppComponentRole = 'web' | 'worker';
/** How to see that the container works. */
interface AppComponentProbes {
  /** Asked until the container has started. */
  readonly startup?: AppProbe;
  /** Asked before it gets requests. */
  readonly readiness?: AppProbe;
  /** Asked to find out whether it must be restarted. */
  readonly liveness?: AppProbe;
}
/** Asked until the container has started. */
interface AppProbe {
  /** Path that answers with success. */
  readonly http?: string;
  /** Only open a connection to the port. */
  readonly tcp?: true;
  /** Seconds between two tries. */
  readonly periodSeconds?: number;
  /** Seconds until a try has failed. */
  readonly timeoutSeconds?: number;
  /** Seconds before the first try. */
  readonly initialDelaySeconds?: number;
  /** Failed tries in a row that count as a failure. */
  readonly failureThreshold?: number;
}
/** What one copy may use. */
interface AppResources {
  /** Processor time that is kept free for it, such as `250m`. */
  readonly cpu?: string;
  /** Memory that is kept free for it, such as `512Mi`. */
  readonly memory?: string;
  /** Most processor time. */
  readonly cpuLimit?: string;
  /** Most memory. */
  readonly memoryLimit?: string;
}
interface AppComponentVolume {
  /** Name of the volume. */
  readonly name: string;
  /** Where it appears in the container. */
  readonly path: string;
  /** Size, such as `10Gi`. */
  readonly size: string;
  /** Include it in backups. */
  readonly backup?: boolean;
}
/** Short form of the most common needs. */
interface AppDependencies {
  /** A PostgreSQL database. */
  readonly postgres?: AppDependenciesPostgres;
  /** A cache that speaks the Redis protocol. */
  readonly redis?: AppDependenciesRedis;
  /** Buckets for files. */
  readonly objectStorage?: AppDependenciesObjectStorage;
  /** A server for outgoing mail. */
  readonly smtp?: AppDependenciesSmtp;
}
/** A PostgreSQL database. */
interface AppDependenciesPostgres {
  /** Major version. */
  readonly version?: AppDependenciesPostgresVersion;
  /** Also give an address without a pool. */
  readonly directUrl?: boolean;
  /** Extensions. */
  readonly extensions?: readonly string[];
}
/** Major version. */
type AppDependenciesPostgresVersion = '14' | '15' | '16' | '17';
/** A cache that speaks the Redis protocol. */
interface AppDependenciesRedis {
  /** Major version. */
  readonly version?: AppDependenciesRedisVersion;
  /** What is dropped when memory is full. */
  readonly maxmemoryPolicy?: AppDependenciesRedisMaxmemoryPolicy;
  /** Keep the data over a restart. */
  readonly persistence?: boolean;
}
/** Major version. */
type AppDependenciesRedisVersion = '7';
/** What is dropped when memory is full. */
type AppDependenciesRedisMaxmemoryPolicy = 'noeviction' | 'allkeys-lru' | 'volatile-lru' | 'allkeys-lfu' | 'volatile-lfu';
/** Buckets for files. */
interface AppDependenciesObjectStorage {
  /** Names of the buckets. */
  readonly buckets: readonly string[];
  /** Buckets that everybody may read. */
  readonly publicBuckets?: readonly string[];
}
/** A server for outgoing mail. */
interface AppDependenciesSmtp {
  /** The app does not start without it. */
  readonly required?: boolean;
}
interface AppSqlNeed {
  readonly type: 'sql';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
  /** Engines that the app works with, in order of preference. `any` means that it uses no dialect of its own. */
  readonly engines: readonly AppSqlEngine[];
  /** Least version of the engine. */
  readonly version?: string;
  /** Extensions of the engine. */
  readonly extensions?: readonly string[];
  /** Changes of the tables. */
  readonly migrations?: AppSqlMigrations;
}
interface AppFilesNeed {
  readonly type: 'files';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
  /** Everybody may read the files. */
  readonly public?: boolean;
  /** Size of the largest file in MB. */
  readonly maxObjectMb?: number;
}
interface AppKeyValueNeed {
  readonly type: 'keyValue';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
  /** Whether a new value is seen at once (`strong`) or after a while. */
  readonly consistency?: AppKeyValueConsistency;
}
interface AppQueueNeed {
  readonly type: 'queue';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
  /** How often a failed message is tried again. */
  readonly maxRetries?: number;
  /** Keep messages that failed for good. */
  readonly deadLetter?: boolean;
  /** How messages reach an app that is no worker. */
  readonly consumer?: AppQueueConsumer;
}
interface AppStateNeed {
  readonly type: 'state';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
  /** Names of the classes that the module exports. */
  readonly classes: readonly string[];
}
interface AppCacheNeed {
  readonly type: 'cache';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
  /** Protocol that the app speaks. */
  readonly protocol?: AppCacheProtocol;
  /** Least version. */
  readonly version?: string;
}
interface AppVectorsNeed {
  readonly type: 'vectors';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
  /** Length of a vector. */
  readonly dimensions: number;
  /** How two vectors are compared. */
  readonly metric?: AppVectorsMetric;
}
interface AppBrowserNeed {
  readonly type: 'browser';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
}
interface AppStepsNeed {
  readonly type: 'steps';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
  /** Names of the classes that the module exports. */
  readonly classes: readonly string[];
}
interface AppImagesNeed {
  readonly type: 'images';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
}
interface AppOtherAppNeed {
  readonly type: 'app';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
  /** Path of the other app that answers 200 without a sign-in. */
  readonly health?: string;
  /** Entry of the catalogue that is offered first. */
  readonly suggest?: string;
}
interface AppMetricsNeed {
  readonly type: 'metrics';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
}
interface AppOutboundNeed {
  readonly type: 'outbound';
  /** Name of the need. The app finds it under this name. */
  readonly name: string;
  /** The app works without it. The person is asked. */
  readonly optional?: boolean;
  /** The person may give the address of an own one instead. */
  readonly external?: AppNeedExternal;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
  /** What the app does with it. */
  readonly purpose?: string;
  /** The hosts. They are shown to the person who installs the app. */
  readonly hosts: readonly AppOutboundHost[];
}
/** One thing that the app needs. */
type AppNeed = AppSqlNeed | AppFilesNeed | AppKeyValueNeed | AppQueueNeed | AppStateNeed | AppCacheNeed | AppVectorsNeed | AppBrowserNeed | AppStepsNeed | AppImagesNeed | AppOtherAppNeed | AppMetricsNeed | AppOutboundNeed;
/** The person may give the address of an own one instead. */
type AppNeedExternal = 'allowed';
/** Engine. */
type AppSqlEngine = 'sqlite' | 'postgres' | 'mysql' | 'any';
/** Changes of the tables. */
interface AppSqlMigrations {
  /** Folder with the migrations, run in the order of their names. */
  readonly dir?: string;
  /** A command that runs the migrations instead, in the container of the app. */
  readonly command?: string;
  /** Migrations that the previous release cannot run with. */
  readonly contract?: readonly string[];
  /** Whether the previous release can run after the command (`expand`) or not (`contract`). */
  readonly commandPhase?: AppSqlMigrationsCommandPhase;
}
/** Whether the previous release can run after the command (`expand`) or not (`contract`). */
type AppSqlMigrationsCommandPhase = 'expand' | 'contract';
/** Whether a new value is seen at once (`strong`) or after a while. */
type AppKeyValueConsistency = 'eventual' | 'strong';
/** How messages reach an app that is no worker. */
interface AppQueueConsumer {
  /** Path that gets the messages. */
  readonly path: string;
}
/** Protocol that the app speaks. */
type AppCacheProtocol = 'redis';
/** How two vectors are compared. */
type AppVectorsMetric = 'cosine' | 'euclidean' | 'dot-product';
type AppOutboundHost = string | AppOutboundHostEntry;
/** Host with its own reason. */
interface AppOutboundHostEntry {
  /** Host. */
  readonly host: string;
  /** What the app does with it. */
  readonly purpose?: string;
}
interface AppSetting {
  /** Name of the setting. */
  readonly name: string;
  /** Keep the value secret. */
  readonly secret?: boolean;
  /** When the app needs it. */
  readonly phase?: AppSettingPhase;
  /** What the setting is for. */
  readonly description?: string;
  /** A fixed value. Never write a secret here. */
  readonly value?: string;
  /** A value of the platform or of a need, such as `${app.url}`. */
  readonly from?: string;
  /** Text with such values inside. */
  readonly template?: string;
  /** Let the platform make the value once. */
  readonly generate?: AppSettingGenerate;
  /** What a value must look like. */
  readonly validate?: AppSettingValidate;
  /** Ask the person who installs the app. */
  readonly prompt?: AppSettingPrompt;
}
/** When the app needs it. */
type AppSettingPhase = 'runtime' | 'build' | 'both';
/** Let the platform make the value once. */
interface AppSettingGenerate {
  /** Kind of the value. */
  readonly kind: AppSettingGenerateKind;
  /** Number of random bytes. */
  readonly bytes?: number;
  /** Number of characters. */
  readonly length?: number;
  /** Characters to choose from. */
  readonly alphabet?: AppSettingGenerateAlphabet;
  /** Kind and format of a pair of keys. */
  readonly keypair?: AppSettingGenerateKeypair;
  /** Whether the value is renewed. */
  readonly rotate?: AppSettingGenerateRotate;
}
/** Kind of the value. */
type AppSettingGenerateKind = 'base64' | 'hex' | 'chars' | 'uuid' | 'keypair';
/** Characters to choose from. */
type AppSettingGenerateAlphabet = 'alnum' | 'alnum-symbols' | 'hex-lower' | 'base64url';
/** Kind and format of a pair of keys. */
interface AppSettingGenerateKeypair {
  /** Kind of the keys. */
  readonly type?: AppSettingGenerateKeypairType;
  /** How the keys are written. */
  readonly format?: AppSettingGenerateKeypairFormat;
  /** Secret of `env` that protects the private key. */
  readonly passwordEnv?: string;
}
/** Kind of the keys. */
type AppSettingGenerateKeypairType = 'ed25519' | 'ec-p256' | 'rsa-2048' | 'rsa-4096';
/** How the keys are written. */
type AppSettingGenerateKeypairFormat = 'pem' | 'base64url-raw' | 'pkcs12';
/** Whether the value is renewed. */
type AppSettingGenerateRotate = 'never';
/** What a value must look like. */
interface AppSettingValidate {
  /** Exact number of characters. */
  readonly length?: number;
  /** Least number of characters. */
  readonly minLength?: number;
  /** Most characters. */
  readonly maxLength?: number;
  /** Regular expression that is found in the value. Write `^` and `$` for the whole value. */
  readonly pattern?: string;
}
/** Ask the person who installs the app. */
interface AppSettingPrompt {
  /** What to enter and where to find it. */
  readonly description: string;
  /** The app does not start without it. */
  readonly required?: boolean;
  /** An example, never a real secret. */
  readonly example?: string;
  /** Settings with the same group are asked for together. */
  readonly group?: string;
}
interface AppJob {
  /** Name of the job. */
  readonly name: string;
  /** When it runs. */
  readonly when: AppJobWhen;
  /** Container whose image and settings it uses. */
  readonly component?: string;
  /** Command to run. */
  readonly command?: readonly string[];
  /** Request to send instead of a command. */
  readonly http?: AppHttpCall;
  /** When it is stopped. */
  readonly timeoutSeconds?: number;
  /** How often it is tried again. */
  readonly retries?: number;
}
/** When it runs. */
type AppJobWhen = 'pre-deploy' | 'first-deploy' | 'post-deploy';
/** A request to the app. */
interface AppHttpCall {
  /** Method of the request. */
  readonly method?: AppHttpCallMethod;
  /** Path of the request. */
  readonly path: string;
  /** Body of the request, sent as JSON. */
  readonly body?: unknown;
  /** Secret of `env` that is sent in `Authorization`. */
  readonly authEnv?: string;
  /** Send the secret as a bearer token or as it is. */
  readonly authScheme?: AppHttpCallAuthScheme;
  /** What counts as success. */
  readonly expect?: AppHttpCallExpect;
}
/** Method of the request. */
type AppHttpCallMethod = 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE';
/** Send the secret as a bearer token or as it is. */
type AppHttpCallAuthScheme = 'bearer' | 'raw';
/** What counts as success. */
interface AppHttpCallExpect {
  readonly status?: readonly number[];
}
interface AppSchedule {
  /** Name of the schedule. */
  readonly name: string;
  /** Five fields: minute, hour, day, month, weekday. */
  readonly schedule: string;
  /** Container whose image and settings it uses. */
  readonly component?: string;
  /** Command to run. */
  readonly command?: readonly string[];
  /** Request to send instead of a command. */
  readonly http?: AppHttpCall;
  /** When it is stopped. */
  readonly timeoutSeconds?: number;
  /** Whether a run may start while the last one is still running. */
  readonly concurrency?: AppScheduleConcurrency;
  /** Whether the schedule runs. On unless switched off. */
  readonly enabled?: boolean;
}
/** Whether a run may start while the last one is still running. */
type AppScheduleConcurrency = 'forbid' | 'allow';
/** How the app learns its address. */
interface AppDomains {
  /** Container that people reach. */
  readonly primaryComponent?: string;
  /** Settings that hold the public address. */
  readonly publicUrlEnv?: readonly string[];
  /** What a new address needs. */
  readonly onChange?: AppDomainsOnChange;
  /** The app calls itself by its public address. */
  readonly needsHairpin?: boolean;
}
/** What a new address needs. */
type AppDomainsOnChange = 'restart' | 'rebuild';
/** Who may open the app. A proposal: the person decides. */
interface AppAccess {
  /** Who may open the app. */
  readonly default?: AppAccessDefault;
  /** Paths that need no sign-in. */
  readonly publicRoutes?: readonly AppAccessPublicRoute[];
  /** Roles besides `user` and `admin`. */
  readonly roles?: readonly AppAccessRole[];
  /** How the app learns who the person is. */
  readonly signIn?: AppAccessSignIn;
  /** Other sites whose pages may call the app. */
  readonly foreignOrigins?: readonly string[];
  /** Who answers the question of a browser before a request from another site. */
  readonly cors?: AppAccessCors;
  /** Other sites that may show the app in a frame. */
  readonly frameable?: readonly string[];
  /** Whether other sites may load files of the app. */
  readonly resourcePolicy?: AppAccessResourcePolicy;
  /** Administrators of the workspace may open the app without being asked for a reason. */
  readonly adminsMayOpen?: boolean;
}
/** Who may open the app. */
type AppAccessDefault = 'members' | 'invited' | 'signed-in' | 'public';
interface AppAccessPublicRoute {
  /** An exact path, or everything below one when it ends with `/*`. */
  readonly path: string;
  /** Methods that are public. Without it `GET` and `HEAD`. */
  readonly methods?: readonly AppAccessPublicRouteMethod[];
  /** For other systems. No session is looked at, the app checks the caller itself. */
  readonly tokenOnly?: boolean;
}
/** Method. */
type AppAccessPublicRouteMethod = 'GET' | 'HEAD' | 'POST' | 'PUT' | 'PATCH' | 'DELETE' | 'OPTIONS';
interface AppAccessRole {
  /** Name of the role. */
  readonly name: string;
  /** What it allows. */
  readonly description: string;
}
/** How the app learns who the person is. */
interface AppAccessSignIn {
  /** A signed token, named header fields, OpenID Connect, or accounts of its own. */
  readonly mode?: AppAccessSignInMode;
  /** Names of the header fields for the mode `headers`. */
  readonly headers?: AppAccessSignInHeaders;
  /** Settings for the mode `oidc`. */
  readonly oidc?: AppAccessSignInOidc;
}
/** A signed token, named header fields, OpenID Connect, or accounts of its own. */
type AppAccessSignInMode = 'identity' | 'headers' | 'oidc' | 'own';
/** Names of the header fields for the mode `headers`. */
interface AppAccessSignInHeaders {
  /** Field with the id of the person. */
  readonly user: string;
  /** Field with the mail address. */
  readonly email?: string;
  /** Field with the name. */
  readonly name?: string;
  /** Field with the roles. */
  readonly roles?: string;
}
/** Settings for the mode `oidc`. */
interface AppAccessSignInOidc {
  /** Names of the settings that the app reads. */
  readonly env: AppAccessSignInOidcEnv;
}
/** Names of the settings that the app reads. */
interface AppAccessSignInOidcEnv {
  /** Address of the issuer. */
  readonly issuer: string;
  /** Id of the client. */
  readonly clientId: string;
  /** Secret of the client. */
  readonly clientSecret: string;
  /** Path that the person returns to. */
  readonly redirectPath?: string;
}
/** Who answers the question of a browser before a request from another site. */
type AppAccessCors = 'gateway' | 'app';
/** Whether other sites may load files of the app. */
type AppAccessResourcePolicy = 'same-origin' | 'cross-origin';
/** Models that the app uses. */
interface AppAi {
  /** Classes of models. The person chooses the model. */
  readonly classes?: readonly AppAiClass[];
  /** A suggestion. The person sets the real limit. */
  readonly suggestedMonthlyLimit?: AppAiSuggestedMonthlyLimit;
}
interface AppAiClass {
  /** Class of the model. */
  readonly name: AppAiClassName;
  /** What the app does with it. */
  readonly purpose?: string;
  /** The app does not work without it. */
  readonly required?: boolean;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
}
/** Class of the model. */
type AppAiClassName = 'chat' | 'fast' | 'reasoning' | 'embeddings' | 'speech-to-text' | 'text-to-speech' | 'image';
/** A suggestion. The person sets the real limit. */
interface AppAiSuggestedMonthlyLimit {
  /** Amount for one month. */
  readonly amount: number;
  /** Currency, such as `USD`. */
  readonly currency: string;
}
interface AppConnection {
  /** The other service. */
  readonly provider: string;
  /** What the app may do there. */
  readonly scopes?: readonly string[];
  /** Act for the person or for the app itself. */
  readonly as?: AppConnectionAs;
  /** What the app does with it. */
  readonly purpose?: string;
  /** The app works without it. */
  readonly optional?: boolean;
  /** Entries of one group are asked for and switched off together. */
  readonly group?: string;
}
/** Act for the person or for the app itself. */
type AppConnectionAs = 'person' | 'app';
/** What agents can do with the app. */
interface AppTools {
  /** Description of the interface as OpenAPI. */
  readonly openapi?: string;
  /** Operations that become tools. Without it all. */
  readonly include?: readonly string[];
  /** Path of the MCP server in the app. */
  readonly mcp?: string;
  /** Offer the tools on the command line too. */
  readonly cli?: boolean;
}
/** Events between apps. */
interface AppEvents {
  /** Events that the app sends. */
  readonly emits?: readonly AppEventsEmit[];
  /** Events that the app wants to get. */
  readonly listens?: readonly AppEventsListen[];
}
interface AppEventsEmit {
  /** Name of the event. */
  readonly name: string;
  /** JSON Schema of its data. */
  readonly schema?: string;
}
interface AppEventsListen {
  /** Name of the event. */
  readonly name: string;
  /** Path that gets the event. */
  readonly path: string;
}
/** Mail of the app. */
interface AppMail {
  /** The app sends mail. */
  readonly sends?: boolean;
  /** The app gets mail. */
  readonly receives?: AppMailReceives;
}
/** The app gets mail. */
interface AppMailReceives {
  /** Path that gets the mail. */
  readonly path: string;
}
/** The app in a window of its own. */
interface AppDesktop {
  /** Square PNG with 1024 pixels. */
  readonly icon?: string;
  /** The first window. */
  readonly window?: AppDesktopWindow;
  /** What the app may do on the computer. The person is asked at first use. */
  readonly abilities?: readonly AppDesktopAbility[];
  /** Keys that work in every program. */
  readonly shortcuts?: readonly AppDesktopShortcut[];
  /** The app on this computer, without a server. */
  readonly local?: AppDesktopLocal;
}
/** The first window. */
interface AppDesktopWindow {
  /** Width. */
  readonly width?: number;
  /** Height. */
  readonly height?: number;
  /** Least width. */
  readonly minWidth?: number;
  /** Least height. */
  readonly minHeight?: number;
  /** Look of the title bar. */
  readonly titleBar?: AppDesktopWindowTitleBar;
}
/** Look of the title bar. */
type AppDesktopWindowTitleBar = 'normal' | 'compact';
/** Ability. */
type AppDesktopAbility = 'notifications' | 'files.open' | 'files.save' | 'clipboard.write' | 'shortcut' | 'autostart' | 'microphone.transcribe' | 'system-audio.transcribe' | 'microphone.record' | 'system-audio.record' | 'insert-text' | 'window' | 'open-link';
interface AppDesktopShortcut {
  /** Name of the shortcut in the code. */
  readonly id: string;
  /** Keys, such as `Ctrl+Shift+Space`. The person may change them. */
  readonly default: string;
  /** What it does. */
  readonly description: string;
}
/** The app on this computer, without a server. */
interface AppDesktopLocal {
  /** The app can run on this computer. */
  readonly supported?: boolean;
  /** Where its data is kept. */
  readonly data?: AppDesktopLocalData;
}
/** Where its data is kept. */
type AppDesktopLocalData = 'local';
/** How the app is presented in a catalogue. */
interface AppCatalog {
  /** One sentence about the app. */
  readonly summary: string;
  /** Markdown file with the long text. */
  readonly description?: string;
  /** Where people find the app. */
  readonly categories?: readonly string[];
  /** Pictures of the app. */
  readonly screenshots?: readonly string[];
  /** Website of the app. */
  readonly homepage?: string;
  /** Where people get help: an address or a mail address. */
  readonly support?: string;
  /** List of changes: a file or an address. */
  readonly changelog?: string;
  /** What happens with personal data: a file or an address. */
  readonly privacy?: string;
  /** The texts in other languages, by language such as `de`. */
  readonly translations?: {
    readonly [name: string]: AppCatalogTranslation;
  };
}
interface AppCatalogTranslation {
  /** One sentence about the app. */
  readonly summary?: string;
  /** Markdown file with the long text. */
  readonly description?: string;
}
/** What is different on one kind of target. */
interface AppTargets {
  /** An edge cloud. */
  readonly 'edge-cloud'?: AppTarget;
  /** A cluster. */
  readonly kubernetes?: AppTarget;
  /** A server. */
  readonly node?: AppTarget;
  /** This computer. */
  readonly local?: AppTarget;
}
/** An edge cloud. */
interface AppTarget {
  /** False when the app cannot run there. */
  readonly supported?: boolean;
  /** Why not, for the person who chooses a target. */
  readonly reason?: string;
  /** Another form there. */
  readonly runtime?: AppRuntime;
  /** Another build there. */
  readonly build?: AppBuild;
  /** Other engines there. */
  readonly needs?: readonly AppTargetNeed[];
  /** Other resources and copies there. */
  readonly components?: readonly AppTargetComponent[];
}
interface AppTargetNeed {
  /** Name of the entry that is changed. */
  readonly name: string;
  /** Engines in order of preference. */
  readonly engines: readonly AppSqlEngine[];
}
interface AppTargetComponent {
  /** Name of the entry that is changed. */
  readonly name: string;
  readonly resources?: AppResources;
  readonly replicas?: number;
}
interface AppEnvironment {
  /** Other values there. */
  readonly env?: readonly AppSetting[];
  /** Who may open the app there. */
  readonly access?: AppEnvironmentAccess;
  /** Other resources there. */
  readonly components?: readonly AppEnvironmentComponent[];
  /** Schedules that are on or off there. */
  readonly cron?: readonly AppEnvironmentSchedule[];
}
/** Who may open the app there. */
interface AppEnvironmentAccess {
  /** Only narrower than in the document. */
  readonly default?: AppAccessDefault;
}
interface AppEnvironmentComponent {
  /** Name of the entry that is changed. */
  readonly name: string;
  readonly resources?: AppResources;
}
interface AppEnvironmentSchedule {
  /** Name of the entry that is changed. */
  readonly name: string;
  /** Whether the schedule runs. */
  readonly enabled: boolean;
}
interface AppSmoke {
  /** Name of the test. */
  readonly name: string;
  /** The request. */
  readonly http: AppSmokeHttp;
  /** Container to ask. */
  readonly component?: string;
  /** What counts as success. */
  readonly expect?: AppSmokeExpect;
  /** Test each release or the first one only. */
  readonly when?: AppSmokeWhen;
}
/** The request. */
interface AppSmokeHttp {
  /** Method of the request. */
  readonly method?: AppSmokeHttpMethod;
  /** Path of the request. */
  readonly path: string;
  /** Body of the request, sent as JSON. */
  readonly body?: unknown;
}
/** Method of the request. */
type AppSmokeHttpMethod = 'GET' | 'HEAD' | 'POST';
/** What counts as success. */
interface AppSmokeExpect {
  readonly status?: readonly number[];
  /** Texts that must be in the answer. */
  readonly bodyContains?: readonly string[];
  /** Texts that must not be in the answer. */
  readonly bodyNotContains?: readonly string[];
  /** Most milliseconds until the answer. */
  readonly maxLatencyMs?: number;
}
/** Test each release or the first one only. */
type AppSmokeWhen = 'always' | 'first-deploy';
interface AppCheck {
  /** Name of the check. */
  readonly name: string;
  /** Command to run. */
  readonly command: string;
  /** A change that fails is not merged. */
  readonly required?: boolean;
  /** When it is stopped. */
  readonly timeoutSeconds?: number;
}
/** Rules for agents that change the code. */
interface AppAgents {
  /** Files with instructions for them. */
  readonly instructionFiles?: readonly string[];
  /** Most changed lines in one change. */
  readonly maxPullRequestChangedLines?: number;
  /** Most changed files in one change. */
  readonly maxPullRequestChangedFiles?: number;
  /** Files whose change a person must merge. */
  readonly requireHumanMergePaths?: readonly string[];
}
/** Take over changes of the project it comes from. */
interface AppUpstreamSync {
  /** Whether it is on. */
  readonly enabled?: boolean;
  /** Five fields: minute, hour, day, month, weekday. */
  readonly schedule?: string;
  /** How changes are taken over. */
  readonly mode?: AppUpstreamSyncMode;
  /** Branch to follow. */
  readonly branch?: string;
}
/** How changes are taken over. */
type AppUpstreamSyncMode = 'merge';
/** Offer own changes to the project it comes from. */
interface AppUpstreamPullRequests {
  /** Whether it is on. */
  readonly enabled?: boolean;
  /** A person must agree first. */
  readonly requireApproval?: boolean;
  /** Most open offers at a time. */
  readonly maxOpen?: number;
}
/** How the app is set up. */
interface AppProvisioning {
  /** Set it up again when the document changes. */
  readonly autoReprovision?: boolean;
}
/**
 * The document with its types. The notes of its author and keys for other readers are left out, so that nothing can act
 * on them. Undefined if a value has a wrong form or the version is newer than this package: `checkDocument` says what it
 * is. Other mistakes do not matter here, so check the document first. The document of `resolveDocument` can be read in
 * the same way.
 */
export declare function readDocument(document: unknown): AppDocument | undefined;
type RightKind = 'access' | 'admins_may_open' | 'sign_in' | 'public_route' | 'public_files' | 'token_route' | 'foreign_origin' | 'frame_origin' | 'cross_origin' | 'app_cors' | 'model' | 'connection' | 'app_connection' | 'ability' | 'host' | 'browser' | 'event' | 'sends_mail' | 'receives_mail' | 'tools' | 'tool_server';
/** Something that an app asks for and a person gives. It is plain data that can be stored as JSON. */
interface Right {
  readonly kind: RightKind;
  /** The level, path, need, bucket, origin, class, other service, ability, host or event. */
  readonly name?: string;
  /** Methods of a route, scopes of a connection, or names of tools. Tools without it are all tools of the app. */
  readonly values?: readonly string[];
  /** What the author of the document says about it. */
  readonly purposes?: readonly string[];
}
/** Only what is `added` or `wider` needs a person. */
type RightChange = 'added' | 'wider' | 'narrower' | 'removed' | 'same';
interface RightLine {
  readonly change: RightChange;
  /** What the document asks for. For `removed` what was given. */
  readonly right: Right;
  /** What was given in its place, when the change is `wider` or `narrower`. */
  readonly before?: readonly Right[];
  /** The right in an English sentence. */
  readonly sentence: string;
}
/** A right in an English sentence. A product may have its own in other languages. */
export declare function describeRight({ kind, name, values }: Right): string;
/**
 * What a document asks for in one place, with the rights that every app has without asking for less. Check the document
 * first: what is wrong is left out here. The order is always the same, and each kind and name is there once.
 */
export declare function rightsOf(document: unknown, place?: AppPlace): Right[];
/**
 * Compare what a document asks for with what was given. Leave out `given` for a new app: it has only what an empty
 * document asks for. A yes to a line counts for its right with these values and reasons, see `keepRights`.
 */
export declare function compareRights(given: readonly Right[] | undefined, wanted: readonly Right[]): RightLine[];
/**
 * What counts now. A right that became narrower or is gone does so at once. Of one that is new or wider only what was
 * given already, until `accepted` has exactly the right of its line. Who may open the app stays as it was decided, also
 * if the document asks for fewer people now.
 */
export declare function keepRights(given: readonly Right[] | undefined, wanted: readonly Right[], accepted?: readonly Right[]): Right[];
/**
 * The rights that a preview may have whose source nobody vouches for: no connections, and nothing that the app does in
 * its own name.
 */
export declare const previewRights: (rights: readonly Right[]) => Right[];
/**
 * A digest of rights, to bind a yes to exactly what a person saw. Take the rights of the lines that need a person. The
 * order does not matter.
 */
export declare function hashRights(rights: readonly Right[]): Promise<string>;
/** The JSON Schema of the document, for editors and for other checks. */
export declare const appDocumentSchema: Readonly<Record<string, unknown>>;
/** The version that a document states. Undefined when the statement is no version. */
export declare function appSpecVersionOf(document: unknown): number | undefined;
/**
 * The environments of a document with their names, in the order of the names. A key that starts with `x-` is a note of
 * the author. Nobody has checked it and nothing may act on it, so it is left out. Check the document first.
 */
export declare function environmentsOf(document: unknown): (readonly [name: string, environment: Record<string, unknown>])[];
/**
 * Whether a setting of `env` is a secret. A generated value always is, so never read the field `secret` alone. If that
 * field is not a plain `false`, the setting counts as a secret.
 */
export declare function isSecretSetting(setting: unknown): boolean;
export type { AppAccess, AppAccessCors, AppAccessDefault, AppAccessPublicRoute, AppAccessPublicRouteMethod, AppAccessResourcePolicy, AppAccessRole, AppAccessSignIn, AppAccessSignInHeaders, AppAccessSignInMode, AppAccessSignInOidc, AppAccessSignInOidcEnv, AppAgents, AppAi, AppAiClass, AppAiClassName, AppAiSuggestedMonthlyLimit, AppAssets, AppAssetsNotFound, AppBlueprint, AppBrowserNeed, AppBuild, AppBuildArg, AppBuildResources, AppBuildService, AppBuildServiceSetting, AppBuildStrategy, AppCacheNeed, AppCacheProtocol, AppCatalog, AppCatalogTranslation, AppCheck, AppComponent, AppComponentProbes, AppComponentRole, AppComponentVolume, AppConnection, AppConnectionAs, AppDependencies, AppDependenciesObjectStorage, AppDependenciesPostgres, AppDependenciesPostgresVersion, AppDependenciesRedis, AppDependenciesRedisMaxmemoryPolicy, AppDependenciesRedisVersion, AppDependenciesSmtp, AppDesktop, AppDesktopAbility, AppDesktopLocal, AppDesktopLocalData, AppDesktopShortcut, AppDesktopWindow, AppDesktopWindowTitleBar, AppDisplay, AppDocument, AppDomains, AppDomainsOnChange, AppEnvironment, AppEnvironmentAccess, AppEnvironmentComponent, AppEnvironmentSchedule, AppEvents, AppEventsEmit, AppEventsListen, AppFacts, AppFilesNeed, AppForm, AppHttpCall, AppHttpCallAuthScheme, AppHttpCallExpect, AppHttpCallMethod, AppImagesNeed, AppIssue, AppIssueCode, AppIssueLevel, AppJob, AppJobWhen, AppKeyValueConsistency, AppKeyValueNeed, AppLicense, AppLicenseClass, AppLicenseSource, AppMail, AppMailReceives, AppMetricsNeed, AppNeed, AppNeedExternal, AppOrigins, AppOtherAppNeed, AppOutboundHost, AppOutboundHostEntry, AppOutboundNeed, AppPlace, AppProbe, AppProvisioning, AppQueueConsumer, AppQueueNeed, AppResources, AppRight, AppRule, AppRuntime, AppRuntimeAlternative, AppSchedule, AppScheduleConcurrency, AppSetting, AppSettingGenerate, AppSettingGenerateAlphabet, AppSettingGenerateKeypair, AppSettingGenerateKeypairFormat, AppSettingGenerateKeypairType, AppSettingGenerateKind, AppSettingGenerateRotate, AppSettingPhase, AppSettingPrompt, AppSettingValidate, AppSmoke, AppSmokeExpect, AppSmokeHttp, AppSmokeHttpMethod, AppSmokeWhen, AppSource, AppSourceRelation, AppSourceUpstream, AppSpec, AppSqlEngine, AppSqlMigrations, AppSqlMigrationsCommandPhase, AppSqlNeed, AppStateNeed, AppStaticFiles, AppStepsNeed, AppTarget, AppTargetComponent, AppTargetNeed, AppTargets, AppTools, AppUpstreamPullRequests, AppUpstreamSync, AppUpstreamSyncMode, AppVectorsMetric, AppVectorsNeed, AppWorker, AppWorkerLimits, ResolvedDocument, Right, RightChange, RightKind, RightLine };
```
