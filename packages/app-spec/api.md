# API report

## dist/index.d.cts

```ts
type AppIssueLevel = 'error' | 'warning' | 'info';
type AppIssueCode = 'required' | 'invalid_type' | 'invalid_enum' | 'out_of_range' | 'pattern' | 'path_outside_repository' | 'unknown_field' | 'unknown_field_newer_version' | 'override_not_allowed' | 'needs_spec_version_2' | 'newer_version_not_effective';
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
    readonly value: string | number;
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
/**
 * Check a document that a YAML or JSON parser has read. It runs nothing, reads nothing else and changes nothing.
 * The issues come sorted: errors first, then by place, then by code. A document that is nested too deeply gets only
 * one issue. Only the first 200 issues name a similar field.
 */
export declare function checkDocument(document: unknown): AppIssue[];
/** The JSON Schema of the document, for editors and for other checks. */
export declare const appDocumentSchema: Readonly<Record<string, unknown>>;
/** The version that a document states. Undefined when the statement is no version. */
export declare function appSpecVersionOf(document: unknown): number | undefined;
/**
 * The environments of a document with their names, in the order of the names. A key that starts with `x-` is a note of
 * the author. Nobody has checked it and nothing may act on it, so it is left out. Check the document first.
 */
export declare function environmentsOf(document: unknown): (readonly [name: string, environment: Record<string, unknown>])[];
export type { AppIssue, AppIssueCode, AppIssueLevel, AppRule };
```

## dist/index.d.ts

```ts
type AppIssueLevel = 'error' | 'warning' | 'info';
type AppIssueCode = 'required' | 'invalid_type' | 'invalid_enum' | 'out_of_range' | 'pattern' | 'path_outside_repository' | 'unknown_field' | 'unknown_field_newer_version' | 'override_not_allowed' | 'needs_spec_version_2' | 'newer_version_not_effective';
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
    readonly value: string | number;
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
/**
 * Check a document that a YAML or JSON parser has read. It runs nothing, reads nothing else and changes nothing.
 * The issues come sorted: errors first, then by place, then by code. A document that is nested too deeply gets only
 * one issue. Only the first 200 issues name a similar field.
 */
export declare function checkDocument(document: unknown): AppIssue[];
/** The JSON Schema of the document, for editors and for other checks. */
export declare const appDocumentSchema: Readonly<Record<string, unknown>>;
/** The version that a document states. Undefined when the statement is no version. */
export declare function appSpecVersionOf(document: unknown): number | undefined;
/**
 * The environments of a document with their names, in the order of the names. A key that starts with `x-` is a note of
 * the author. Nobody has checked it and nothing may act on it, so it is left out. Check the document first.
 */
export declare function environmentsOf(document: unknown): (readonly [name: string, environment: Record<string, unknown>])[];
export type { AppIssue, AppIssueCode, AppIssueLevel, AppRule };
```
