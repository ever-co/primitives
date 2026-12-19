# API report

## dist/index.d.cts

```ts
type AppIssueLevel = 'error' | 'warning' | 'info';
type AppIssueCode = 'required' | 'invalid_type' | 'invalid_enum' | 'out_of_range' | 'pattern' | 'path_outside_repository' | 'unknown_field' | 'unknown_field_newer_version' | 'override_not_allowed' | 'needs_spec_version_2' | 'newer_version_not_effective' | 'web_component_needs_port' | 'worker_port_forbidden' | 'worker_probe_without_port' | 'strategy_requires_components' | 'components_require_strategy' | 'primary_component_invalid' | 'duplicate_name' | 'env_source_count' | 'literal_secret_value' | 'generated_not_secret' | 'literal_secret_in_build_args' | 'prompt_example_secret' | 'upstream_pr_approval_required' | 'upstream_forbidden_for_link' | 'upstream_sync_requires_upstream' | 'upstream_prs_require_fork' | 'component_ref_unknown' | 'http_job_requires_web_component' | 'limit_below_request' | 'volume_replicas' | 'image_not_pinned' | 'advisory_check' | 'schedule_too_frequent' | 'cron_invalid' | 'reserved_env_name' | 'license_declared_mismatch' | 'keypair_format_unsupported' | 'keypair_password_invalid' | 'sourceOfferMissing' | 'public_bucket_undeclared' | 'blueprint_repo_outside_org' | 'exactly_one_of' | 'reference_syntax' | 'reference_unresolved' | 'secret_reference_not_secret' | 'phase_mismatch' | 'template_cycle' | 'template_too_deep' | 'generate_validate_conflict' | 'pattern_unsupported' | 'secret_build_arg' | 'auth_env_not_secret' | 'form_forbids_field' | 'public_route_too_wide' | 'public_access_proposed' | 'purpose_missing' | 'secret_in_document' | 'reserved_name' | 'need_declared_twice' | 'environment_wider_access' | 'category_unknown';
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
/** What only the caller can know. A rule whose fact is missing is left out. */
interface AppFacts extends AccessFacts {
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
 * Some rules need to know more than the document. Give what you know in `facts`.
 */
export declare function checkDocument(document: unknown, facts?: AppFacts): AppIssue[];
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
export type { AppFacts, AppIssue, AppIssueCode, AppIssueLevel, AppRight, AppRule };
```

## dist/index.d.ts

```ts
type AppIssueLevel = 'error' | 'warning' | 'info';
type AppIssueCode = 'required' | 'invalid_type' | 'invalid_enum' | 'out_of_range' | 'pattern' | 'path_outside_repository' | 'unknown_field' | 'unknown_field_newer_version' | 'override_not_allowed' | 'needs_spec_version_2' | 'newer_version_not_effective' | 'web_component_needs_port' | 'worker_port_forbidden' | 'worker_probe_without_port' | 'strategy_requires_components' | 'components_require_strategy' | 'primary_component_invalid' | 'duplicate_name' | 'env_source_count' | 'literal_secret_value' | 'generated_not_secret' | 'literal_secret_in_build_args' | 'prompt_example_secret' | 'upstream_pr_approval_required' | 'upstream_forbidden_for_link' | 'upstream_sync_requires_upstream' | 'upstream_prs_require_fork' | 'component_ref_unknown' | 'http_job_requires_web_component' | 'limit_below_request' | 'volume_replicas' | 'image_not_pinned' | 'advisory_check' | 'schedule_too_frequent' | 'cron_invalid' | 'reserved_env_name' | 'license_declared_mismatch' | 'keypair_format_unsupported' | 'keypair_password_invalid' | 'sourceOfferMissing' | 'public_bucket_undeclared' | 'blueprint_repo_outside_org' | 'exactly_one_of' | 'reference_syntax' | 'reference_unresolved' | 'secret_reference_not_secret' | 'phase_mismatch' | 'template_cycle' | 'template_too_deep' | 'generate_validate_conflict' | 'pattern_unsupported' | 'secret_build_arg' | 'auth_env_not_secret' | 'form_forbids_field' | 'public_route_too_wide' | 'public_access_proposed' | 'purpose_missing' | 'secret_in_document' | 'reserved_name' | 'need_declared_twice' | 'environment_wider_access' | 'category_unknown';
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
/** What only the caller can know. A rule whose fact is missing is left out. */
interface AppFacts extends AccessFacts {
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
 * Some rules need to know more than the document. Give what you know in `facts`.
 */
export declare function checkDocument(document: unknown, facts?: AppFacts): AppIssue[];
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
export type { AppFacts, AppIssue, AppIssueCode, AppIssueLevel, AppRight, AppRule };
```
