# API report

## dist/index.d.cts

```ts
export declare const VERSION_PROPERTY = "version";
export declare const IF_MATCH_HEADER = "if-match";
export declare const VERSIONED_METADATA_KEY = "VERSIONED_METADATA";
export declare const VERSION_EXPECTATION_PROPERTY = "versionExpectation";
export type VersionParseFailure = 'malformed';
export interface IVersionExpectation {
  wildcard: boolean;
  versions: number[];
  target?: string;
}
export type IfMatchParse = {
  status: 'match';
  expectation: IVersionExpectation;
} | {
  status: 'invalid';
  reason: VersionParseFailure;
};
export type VersionPrecondition = {
  action: 'SKIP';
} | {
  action: 'REQUIRE';
} | {
  action: 'INVALID';
  reason: VersionParseFailure;
} | {
  action: 'NOT_FOUND';
} | {
  action: 'PROCEED';
  expected: number;
  wildcard: boolean;
  versions: number[];
} | {
  action: 'CONFLICT';
  expectedVersion: number;
  actualVersion: number;
};
export type VersionedWriteOutcome = {
  status: 'written';
  version: number;
} | {
  status: 'conflict';
  expectedVersion: number;
  actualVersion?: number;
} | {
  status: 'missing';
};
export declare function isReadOnlyMethod(method?: string): boolean;
export declare function parseEntityVersion(value: unknown): number | null;
/** Support numeric tags and the weak tag spelling used by existing clients. */
export declare function parseEntityTag(value: unknown): number | null;
export declare function formatEntityTag(version: number): string;
export declare function bumpVersion(current?: number | null): number;
export declare function parseIfMatch(header: unknown): IfMatchParse | null;
/** Prefer the nested version. Never coerce an object or array into an accepted version. */
export declare function versionFromResolverArgs(args: unknown): string | undefined;
export declare function matchesExpectation(expectation: IVersionExpectation, actual?: number | null): boolean;
/** Preflight only. The update must still include the accepted version in its predicate. */
export declare function evaluateVersionPrecondition(input: {
  ifMatch?: unknown;
  write: boolean;
  required?: boolean;
  exists?: boolean;
  currentVersion?: number | null;
}): VersionPrecondition;
export declare function evaluateVersionedWrite(input: {
  affected: number;
  expected: number;
  actualVersion?: number | null;
  exists?: boolean;
}): VersionedWriteOutcome;
/** Snapshot client intent before awaiting the row. A stale list must never acquire the observed version. */
export declare function resolveExpectedVersion(expectation: IVersionExpectation, readCurrent: () => Promise<number | null>): Promise<number | null>;
```

## dist/index.d.ts

```ts
export declare const VERSION_PROPERTY = "version";
export declare const IF_MATCH_HEADER = "if-match";
export declare const VERSIONED_METADATA_KEY = "VERSIONED_METADATA";
export declare const VERSION_EXPECTATION_PROPERTY = "versionExpectation";
export type VersionParseFailure = 'malformed';
export interface IVersionExpectation {
  wildcard: boolean;
  versions: number[];
  target?: string;
}
export type IfMatchParse = {
  status: 'match';
  expectation: IVersionExpectation;
} | {
  status: 'invalid';
  reason: VersionParseFailure;
};
export type VersionPrecondition = {
  action: 'SKIP';
} | {
  action: 'REQUIRE';
} | {
  action: 'INVALID';
  reason: VersionParseFailure;
} | {
  action: 'NOT_FOUND';
} | {
  action: 'PROCEED';
  expected: number;
  wildcard: boolean;
  versions: number[];
} | {
  action: 'CONFLICT';
  expectedVersion: number;
  actualVersion: number;
};
export type VersionedWriteOutcome = {
  status: 'written';
  version: number;
} | {
  status: 'conflict';
  expectedVersion: number;
  actualVersion?: number;
} | {
  status: 'missing';
};
export declare function isReadOnlyMethod(method?: string): boolean;
export declare function parseEntityVersion(value: unknown): number | null;
/** Support numeric tags and the weak tag spelling used by existing clients. */
export declare function parseEntityTag(value: unknown): number | null;
export declare function formatEntityTag(version: number): string;
export declare function bumpVersion(current?: number | null): number;
export declare function parseIfMatch(header: unknown): IfMatchParse | null;
/** Prefer the nested version. Never coerce an object or array into an accepted version. */
export declare function versionFromResolverArgs(args: unknown): string | undefined;
export declare function matchesExpectation(expectation: IVersionExpectation, actual?: number | null): boolean;
/** Preflight only. The update must still include the accepted version in its predicate. */
export declare function evaluateVersionPrecondition(input: {
  ifMatch?: unknown;
  write: boolean;
  required?: boolean;
  exists?: boolean;
  currentVersion?: number | null;
}): VersionPrecondition;
export declare function evaluateVersionedWrite(input: {
  affected: number;
  expected: number;
  actualVersion?: number | null;
  exists?: boolean;
}): VersionedWriteOutcome;
/** Snapshot client intent before awaiting the row. A stale list must never acquire the observed version. */
export declare function resolveExpectedVersion(expectation: IVersionExpectation, readCurrent: () => Promise<number | null>): Promise<number | null>;
```
