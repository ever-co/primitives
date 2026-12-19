# API report

## dist/index.d.cts

```ts
type AppIssueLevel = 'error' | 'warning' | 'info';
type AppIssueCode = 'required' | 'invalid_type' | 'invalid_enum' | 'out_of_range' | 'pattern' | 'path_outside_repository' | 'unknown_field' | 'unknown_field_newer_version' | 'override_not_allowed' | 'needs_spec_version_2' | 'newer_version_not_effective' | 'web_component_needs_port' | 'worker_port_forbidden' | 'worker_probe_without_port' | 'strategy_requires_components' | 'components_require_strategy' | 'primary_component_invalid' | 'duplicate_name' | 'env_source_count' | 'literal_secret_value' | 'generated_not_secret' | 'literal_secret_in_build_args' | 'prompt_example_secret' | 'upstream_pr_approval_required' | 'upstream_forbidden_for_link' | 'upstream_sync_requires_upstream' | 'upstream_prs_require_fork' | 'component_ref_unknown' | 'http_job_requires_web_component' | 'limit_below_request' | 'volume_replicas' | 'image_not_pinned' | 'advisory_check' | 'schedule_too_frequent' | 'cron_invalid' | 'reserved_env_name' | 'license_declared_mismatch' | 'keypair_format_unsupported' | 'keypair_password_invalid' | 'sourceOfferMissing' | 'public_bucket_undeclared' | 'blueprint_repo_outside_org' | 'exactly_one_of' | 'reference_syntax' | 'reference_unresolved' | 'secret_reference_not_secret' | 'phase_mismatch' | 'template_cycle' | 'template_too_deep' | 'generate_validate_conflict' | 'pattern_unsupported' | 'secret_build_arg' | 'auth_env_not_secret' | 'form_forbids_field' | 'public_route_too_wide' | 'public_access_proposed' | 'purpose_missing' | 'secret_in_document' | 'reserved_name' | 'need_declared_twice' | 'environment_wider_access' | 'category_unknown' | 'override_unknown_name' | 'environment_shows_secret' | 'target_excluded' | 'form_unavailable' | 'sql_engine_unavailable' | 'settled_engine_unavailable' | 'need_unavailable' | 'need_option_missing' | 'sqlite_one_copy' | 'sign_in_mode_unavailable' | 'limit_above_target' | 'service_unavailable' | 'rights_waiting' | 'preview_rights_withheld';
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
export type { AppFacts, AppIssue, AppIssueCode, AppIssueLevel, AppOrigins, AppPlace, AppRight, AppRule, ResolvedDocument, Right, RightChange, RightKind, RightLine };
```

## dist/index.d.ts

```ts
type AppIssueLevel = 'error' | 'warning' | 'info';
type AppIssueCode = 'required' | 'invalid_type' | 'invalid_enum' | 'out_of_range' | 'pattern' | 'path_outside_repository' | 'unknown_field' | 'unknown_field_newer_version' | 'override_not_allowed' | 'needs_spec_version_2' | 'newer_version_not_effective' | 'web_component_needs_port' | 'worker_port_forbidden' | 'worker_probe_without_port' | 'strategy_requires_components' | 'components_require_strategy' | 'primary_component_invalid' | 'duplicate_name' | 'env_source_count' | 'literal_secret_value' | 'generated_not_secret' | 'literal_secret_in_build_args' | 'prompt_example_secret' | 'upstream_pr_approval_required' | 'upstream_forbidden_for_link' | 'upstream_sync_requires_upstream' | 'upstream_prs_require_fork' | 'component_ref_unknown' | 'http_job_requires_web_component' | 'limit_below_request' | 'volume_replicas' | 'image_not_pinned' | 'advisory_check' | 'schedule_too_frequent' | 'cron_invalid' | 'reserved_env_name' | 'license_declared_mismatch' | 'keypair_format_unsupported' | 'keypair_password_invalid' | 'sourceOfferMissing' | 'public_bucket_undeclared' | 'blueprint_repo_outside_org' | 'exactly_one_of' | 'reference_syntax' | 'reference_unresolved' | 'secret_reference_not_secret' | 'phase_mismatch' | 'template_cycle' | 'template_too_deep' | 'generate_validate_conflict' | 'pattern_unsupported' | 'secret_build_arg' | 'auth_env_not_secret' | 'form_forbids_field' | 'public_route_too_wide' | 'public_access_proposed' | 'purpose_missing' | 'secret_in_document' | 'reserved_name' | 'need_declared_twice' | 'environment_wider_access' | 'category_unknown' | 'override_unknown_name' | 'environment_shows_secret' | 'target_excluded' | 'form_unavailable' | 'sql_engine_unavailable' | 'settled_engine_unavailable' | 'need_unavailable' | 'need_option_missing' | 'sqlite_one_copy' | 'sign_in_mode_unavailable' | 'limit_above_target' | 'service_unavailable' | 'rights_waiting' | 'preview_rights_withheld';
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
export type { AppFacts, AppIssue, AppIssueCode, AppIssueLevel, AppOrigins, AppPlace, AppRight, AppRule, ResolvedDocument, Right, RightChange, RightKind, RightLine };
```
