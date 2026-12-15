# API report

## dist/index.d.cts

```ts
export type ErrorDetail = string | number | boolean | null;
export type ErrorDetails = Readonly<Record<string, ErrorDetail>>;
export interface ErrorData<Code extends string = string> {
  readonly code: Code;
  readonly message: string;
  readonly details: ErrorDetails;
}
/** A stable domain code is independent of the transport, status and display language. */
export declare class DomainError<Code extends string = string> extends Error implements ErrorData<Code> {
  readonly code: Code;
  readonly details: ErrorDetails;
  constructor(code: Code, message: string, details?: ErrorDetails);
  toJSON(): ErrorData<Code>;
}
/** Check a live exception. Treat decoded JSON as untrusted input. */
export declare function isDomainError(value: unknown): value is DomainError;
```

## dist/index.d.ts

```ts
export type ErrorDetail = string | number | boolean | null;
export type ErrorDetails = Readonly<Record<string, ErrorDetail>>;
export interface ErrorData<Code extends string = string> {
  readonly code: Code;
  readonly message: string;
  readonly details: ErrorDetails;
}
/** A stable domain code is independent of the transport, status and display language. */
export declare class DomainError<Code extends string = string> extends Error implements ErrorData<Code> {
  readonly code: Code;
  readonly details: ErrorDetails;
  constructor(code: Code, message: string, details?: ErrorDetails);
  toJSON(): ErrorData<Code>;
}
/** Check a live exception. Treat decoded JSON as untrusted input. */
export declare function isDomainError(value: unknown): value is DomainError;
```
