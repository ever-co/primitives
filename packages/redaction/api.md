# API report

## dist/index.d.cts

```ts
/** Locations are UTF-16 offsets after normalization. The sample never contains input bytes. */
export interface SecretMatch {
  pattern: string;
  matched: string;
  index: number;
}
export declare function scanForSecrets(body: string): SecretMatch[];
export declare function containsSecret(body: string): boolean;
export declare function redactSecrets(body: string): {
  cleaned: string;
  redactions: number;
};
export declare function redactErrorText(text: string): string;
export type GenerationText = {
  error?: unknown;
  errorMessage?: unknown;
  warnings?: unknown;
  recentLogs?: unknown;
  logs?: unknown;
};
export declare function redactGenerationText<T extends GenerationText | null | undefined>(value: T): T;
export declare const REDACTED_HEADERS: readonly string[];
export declare const REDACTED_BODY_FIELDS: readonly string[];
type HeaderValue = string | string[] | undefined;
type Headers = Record<string, HeaderValue>;
export declare function redactHeaders(headers: Headers | undefined, extra?: readonly string[]): Headers;
/** Copy JSON data. Never evaluate accessor properties. Stop at cycles and excessive depth. */
export declare function redactBody(input: unknown): unknown;
/** Cover overlapping occurrences before replacing any ranges. Ignore literals shorter than four code units. */
export declare function redactString(value: string, secrets: readonly string[]): string;
export declare const REDACTED_MARKER = "[redacted]";
export declare function redactSecretUrl<T extends string | null | undefined>(url: T): T;
export declare function redactSecretValue<T extends string | null | undefined>(text: T): T;
export {};
```

## dist/index.d.ts

```ts
/** Locations are UTF-16 offsets after normalization. The sample never contains input bytes. */
export interface SecretMatch {
  pattern: string;
  matched: string;
  index: number;
}
export declare function scanForSecrets(body: string): SecretMatch[];
export declare function containsSecret(body: string): boolean;
export declare function redactSecrets(body: string): {
  cleaned: string;
  redactions: number;
};
export declare function redactErrorText(text: string): string;
export type GenerationText = {
  error?: unknown;
  errorMessage?: unknown;
  warnings?: unknown;
  recentLogs?: unknown;
  logs?: unknown;
};
export declare function redactGenerationText<T extends GenerationText | null | undefined>(value: T): T;
export declare const REDACTED_HEADERS: readonly string[];
export declare const REDACTED_BODY_FIELDS: readonly string[];
type HeaderValue = string | string[] | undefined;
type Headers = Record<string, HeaderValue>;
export declare function redactHeaders(headers: Headers | undefined, extra?: readonly string[]): Headers;
/** Copy JSON data. Never evaluate accessor properties. Stop at cycles and excessive depth. */
export declare function redactBody(input: unknown): unknown;
/** Cover overlapping occurrences before replacing any ranges. Ignore literals shorter than four code units. */
export declare function redactString(value: string, secrets: readonly string[]): string;
export declare const REDACTED_MARKER = "[redacted]";
export declare function redactSecretUrl<T extends string | null | undefined>(url: T): T;
export declare function redactSecretValue<T extends string | null | undefined>(text: T): T;
export {};
```
