# API report

## dist/index.d.cts

```ts
export declare const IDEMPOTENCY_KEY_HEADER = "idempotency-key";
export declare const IDEMPOTENCY_REPLAYED_HEADER = "Idempotency-Replayed";
export declare const IDEMPOTENCY_ORIGINAL_REQUEST_HEADER = "Idempotency-Original-Request";
export declare const RETRY_AFTER_HEADER = "Retry-After";
export declare const IDEMPOTENT_METADATA_KEY = "IDEMPOTENT_METADATA";
export declare const MIN_IDEMPOTENCY_KEY_LENGTH = 8;
export declare const MAX_IDEMPOTENCY_KEY_LENGTH = 255;
export declare const MAX_STORED_RESPONSE_BYTES: number;
export declare const MIN_RETENTION_SECONDS = 60;
export declare const MAX_RETENTION_SECONDS: number;
export declare const IDEMPOTENCY_KEY_MEMBER = "idempotencyKey";
export type JsonData = null | boolean | number | string | JsonData[] | {
  [key: string]: JsonData;
};
export type IdempotencyPlan = {
  action: 'SKIP';
} | {
  action: 'REQUIRE_KEY';
} | {
  action: 'INVALID_KEY';
  reason: 'too-short' | 'too-long';
} | {
  action: 'EXECUTE';
} | {
  action: 'REPLAY';
  status: number;
  body: JsonData | undefined;
  replayedAt: string | undefined;
} | {
  action: 'IN_FLIGHT';
  retryAfterMs: number;
} | {
  action: 'REUSED_KEY';
  expectedHashPrefix: string;
  actualHashPrefix: string;
};
export interface IIdempotencyPlanInput {
  method?: string;
  key?: unknown;
  required?: boolean;
  requestHash?: string;
  claim?: {
    outcome: string;
    response?: {
      status: number;
      body?: JsonData;
    };
    retryAfterMs?: number;
    record?: {
      requestHash?: string;
      createdAt?: Date | string;
    };
  };
}
export declare function isSafeMethod(method?: string): boolean;
export declare function normalizeIdempotencyKey(value: unknown): string | null;
export declare function isValidIdempotencyKey(key: string): boolean;
export declare function hashPrefix(hash?: string): string;
/** Use the same key order and number representation across request retries. */
export declare function stableStringify(value: unknown): string;
export declare function canonicalizeQuery(query: unknown): string;
export declare function canonicalizePath(path: unknown): string;
export interface RequestBody {
  rawBody?: string | Uint8Array | null;
  body?: unknown;
}
export declare function canonicalizeBody(request: RequestBody): string;
export declare function idempotencyKeyFromResolverArgs(args: unknown): unknown;
export interface HttpRequest extends RequestBody {
  method?: string;
  path?: string;
  query?: unknown;
}
export interface GraphqlRequest {
  operation?: string;
  fieldName?: string;
  args?: unknown;
}
export type SyncSha256 = (canonical: string) => string;
export declare function buildRequestHash(request: HttpRequest): Promise<string>;
export declare function buildRequestHash(request: HttpRequest, sha256: SyncSha256): string;
export declare function buildGraphqlRequestHash(request: GraphqlRequest): Promise<string>;
export declare function buildGraphqlRequestHash(request: GraphqlRequest, sha256: SyncSha256): string;
export declare function serializeResponseForStorage(body: unknown, capBytes?: number): {
  stored?: JsonData;
  dropped: boolean;
};
export declare function clampRetentionSeconds(seconds?: number): number | undefined;
/** Before storage, EXECUTE permits a claim attempt only. Run work after the host obtains ownership. */
export declare function planIdempotentRequest(input: IIdempotencyPlanInput): IdempotencyPlan;
```

## dist/index.d.ts

```ts
export declare const IDEMPOTENCY_KEY_HEADER = "idempotency-key";
export declare const IDEMPOTENCY_REPLAYED_HEADER = "Idempotency-Replayed";
export declare const IDEMPOTENCY_ORIGINAL_REQUEST_HEADER = "Idempotency-Original-Request";
export declare const RETRY_AFTER_HEADER = "Retry-After";
export declare const IDEMPOTENT_METADATA_KEY = "IDEMPOTENT_METADATA";
export declare const MIN_IDEMPOTENCY_KEY_LENGTH = 8;
export declare const MAX_IDEMPOTENCY_KEY_LENGTH = 255;
export declare const MAX_STORED_RESPONSE_BYTES: number;
export declare const MIN_RETENTION_SECONDS = 60;
export declare const MAX_RETENTION_SECONDS: number;
export declare const IDEMPOTENCY_KEY_MEMBER = "idempotencyKey";
export type JsonData = null | boolean | number | string | JsonData[] | {
  [key: string]: JsonData;
};
export type IdempotencyPlan = {
  action: 'SKIP';
} | {
  action: 'REQUIRE_KEY';
} | {
  action: 'INVALID_KEY';
  reason: 'too-short' | 'too-long';
} | {
  action: 'EXECUTE';
} | {
  action: 'REPLAY';
  status: number;
  body: JsonData | undefined;
  replayedAt: string | undefined;
} | {
  action: 'IN_FLIGHT';
  retryAfterMs: number;
} | {
  action: 'REUSED_KEY';
  expectedHashPrefix: string;
  actualHashPrefix: string;
};
export interface IIdempotencyPlanInput {
  method?: string;
  key?: unknown;
  required?: boolean;
  requestHash?: string;
  claim?: {
    outcome: string;
    response?: {
      status: number;
      body?: JsonData;
    };
    retryAfterMs?: number;
    record?: {
      requestHash?: string;
      createdAt?: Date | string;
    };
  };
}
export declare function isSafeMethod(method?: string): boolean;
export declare function normalizeIdempotencyKey(value: unknown): string | null;
export declare function isValidIdempotencyKey(key: string): boolean;
export declare function hashPrefix(hash?: string): string;
/** Use the same key order and number representation across request retries. */
export declare function stableStringify(value: unknown): string;
export declare function canonicalizeQuery(query: unknown): string;
export declare function canonicalizePath(path: unknown): string;
export interface RequestBody {
  rawBody?: string | Uint8Array | null;
  body?: unknown;
}
export declare function canonicalizeBody(request: RequestBody): string;
export declare function idempotencyKeyFromResolverArgs(args: unknown): unknown;
export interface HttpRequest extends RequestBody {
  method?: string;
  path?: string;
  query?: unknown;
}
export interface GraphqlRequest {
  operation?: string;
  fieldName?: string;
  args?: unknown;
}
export type SyncSha256 = (canonical: string) => string;
export declare function buildRequestHash(request: HttpRequest): Promise<string>;
export declare function buildRequestHash(request: HttpRequest, sha256: SyncSha256): string;
export declare function buildGraphqlRequestHash(request: GraphqlRequest): Promise<string>;
export declare function buildGraphqlRequestHash(request: GraphqlRequest, sha256: SyncSha256): string;
export declare function serializeResponseForStorage(body: unknown, capBytes?: number): {
  stored?: JsonData;
  dropped: boolean;
};
export declare function clampRetentionSeconds(seconds?: number): number | undefined;
/** Before storage, EXECUTE permits a claim attempt only. Run work after the host obtains ownership. */
export declare function planIdempotentRequest(input: IIdempotencyPlanInput): IdempotencyPlan;
```
