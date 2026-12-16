// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

export const IDEMPOTENCY_KEY_HEADER = 'idempotency-key';
export const IDEMPOTENCY_REPLAYED_HEADER = 'Idempotency-Replayed';
export const IDEMPOTENCY_ORIGINAL_REQUEST_HEADER = 'Idempotency-Original-Request';
export const RETRY_AFTER_HEADER = 'Retry-After';
export const IDEMPOTENT_METADATA_KEY = 'IDEMPOTENT_METADATA';
export const MIN_IDEMPOTENCY_KEY_LENGTH = 8;
export const MAX_IDEMPOTENCY_KEY_LENGTH = 255;
export const MAX_STORED_RESPONSE_BYTES = 1024 * 1024;
export const MIN_RETENTION_SECONDS = 60;
export const MAX_RETENTION_SECONDS = 7 * 24 * 60 * 60;
export const IDEMPOTENCY_KEY_MEMBER = 'idempotencyKey';

export type JsonData = null | boolean | number | string | JsonData[] | { [key: string]: JsonData };
export type IdempotencyPlan =
  | { action: 'SKIP' }
  | { action: 'REQUIRE_KEY' }
  | { action: 'INVALID_KEY'; reason: 'too-short' | 'too-long' }
  | { action: 'EXECUTE' }
  | { action: 'REPLAY'; status: number; body: JsonData | undefined; replayedAt: string | undefined }
  | { action: 'IN_FLIGHT'; retryAfterMs: number }
  | { action: 'REUSED_KEY'; expectedHashPrefix: string; actualHashPrefix: string };

export interface IIdempotencyPlanInput {
  method?: string;
  key?: unknown;
  required?: boolean;
  requestHash?: string;
  claim?: {
    outcome: string;
    response?: { status: number; body?: JsonData };
    retryAfterMs?: number;
    record?: { requestHash?: string; createdAt?: Date | string };
  };
}

export function isSafeMethod(method?: string): boolean {
  return typeof method === 'string' && ['GET', 'HEAD', 'OPTIONS'].includes(method.toUpperCase());
}

export function normalizeIdempotencyKey(value: unknown): string | null {
  const first: unknown = Array.isArray(value) ? value[0] : value;
  return typeof first === 'string' ? first.trim() || null : null;
}

export function isValidIdempotencyKey(key: string): boolean {
  return typeof key === 'string' && key.length >= MIN_IDEMPOTENCY_KEY_LENGTH && key.length <= MAX_IDEMPOTENCY_KEY_LENGTH;
}

export function hashPrefix(hash?: string): string {
  return typeof hash === 'string' ? hash.slice(0, 8) : '';
}

function invalid(): never {
  throw new DomainError('IDEMPOTENCY_REQUEST_INVALID', 'Expected a bounded JSON value or a UTF-8 request body.');
}

function field(object: object, key: string): unknown {
  const desc = Object.getOwnPropertyDescriptor(object, key);
  if (!desc) return undefined;
  if (!('value' in desc)) invalid();
  return desc.value;
}

function record(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === 'object' && !Array.isArray(value);
}

/** Use the same key order and number representation across request retries. */
export function stableStringify(value: unknown): string {
  let remaining = 100_000;
  function encode(item: unknown, depth: number): string {
    if (--remaining < 0 || depth > 64) invalid();
    if (item === undefined || item === null) return 'null';
    if (typeof item === 'string' || typeof item === 'boolean') return JSON.stringify(item);
    if (typeof item === 'number' && Number.isFinite(item)) return JSON.stringify(item);
    if (item instanceof Date && Number.isFinite(item.getTime())) return JSON.stringify(item.toISOString());
    if (Array.isArray(item)) {
      if (item.length > remaining) invalid();
      const parts: string[] = [];
      for (let i = 0; i < item.length; i++) parts.push(encode(field(item, String(i)), depth + 1));
      return '[' + parts.join(',') + ']';
    }
    if (!record(item)) invalid();
    const proto: unknown = Object.getPrototypeOf(item);
    if (proto !== null && proto !== Object.prototype) invalid();
    const keys = Object.keys(item);
    if (keys.length > remaining) invalid();
    const entries: string[] = [];
    for (const key of keys.sort()) {
      const member = field(item, key);
      if (member !== undefined) entries.push(JSON.stringify(key) + ':' + encode(member, depth + 1));
    }
    return '{' + entries.join(',') + '}';
  }
  return encode(value, 0);
}

export function canonicalizeQuery(query: unknown): string {
  if (query === undefined || query === null) return '';
  if (typeof query !== 'string') return stableStringify(query);
  const text = query.startsWith('?') ? query.slice(1) : query;
  if (!text) return '';
  const groups = new Map<string, string[]>();
  for (const [key, value] of new URLSearchParams(text)) {
    const group = groups.get(key);
    if (group) group.push(value);
    else groups.set(key, [value]);
  }
  return stableStringify(Object.fromEntries(
    Array.from(groups, ([key, values]) => [key, values.length === 1 ? values[0] : values]),
  ));
}

export function canonicalizePath(path: unknown): string {
  return typeof path === 'string' ? path.split(/[?#]/, 1)[0]! : '';
}

export interface RequestBody {
  rawBody?: string | Uint8Array | null;
  body?: unknown;
}

export function canonicalizeBody(request: RequestBody): string {
  const { body, rawBody } = request;
  if (body !== undefined && body !== null && !(record(body) && Object.keys(body).length === 0)) {
    return stableStringify(body);
  }
  if (rawBody === undefined || rawBody === null) return stableStringify(body);
  let text: string;
  try {
    text = typeof rawBody === 'string' ? rawBody : new TextDecoder('utf-8', { fatal: true, ignoreBOM: true }).decode(rawBody);
  } catch {
    return invalid();
  }
  if (!text.trim()) return stableStringify(body);
  let decoded: unknown;
  try {
    decoded = JSON.parse(text);
  } catch {
    return text;
  }
  return stableStringify(decoded);
}

export function idempotencyKeyFromResolverArgs(args: unknown): unknown {
  if (!record(args)) return undefined;
  const input = field(args, 'input');
  if (record(input) && Object.hasOwn(input, IDEMPOTENCY_KEY_MEMBER)) return field(input, IDEMPOTENCY_KEY_MEMBER);
  return field(args, IDEMPOTENCY_KEY_MEMBER);
}

function withoutKey(value: unknown, root: boolean): unknown {
  if (!record(value)) return value;
  const entries = Object.keys(value).filter(key => key !== IDEMPOTENCY_KEY_MEMBER).map(key => {
    const item = field(value, key);
    return [key, root && key === 'input' ? withoutKey(item, false) : item];
  });
  return Object.fromEntries(entries);
}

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

async function digest(input: string): Promise<string> {
  try {
    const hash = await globalThis.crypto.subtle.digest('SHA-256', new TextEncoder().encode(input));
    return Array.from(new Uint8Array(hash), byte => byte.toString(16).padStart(2, '0')).join('');
  } catch {
    throw new DomainError('IDEMPOTENCY_HASH_FAILED', 'Could not fingerprint the request.');
  }
}

function fingerprint(input: string[], sync?: SyncSha256): string | Promise<string> {
  const canonical = JSON.stringify(input);
  if (!sync) return digest(canonical);
  const result = sync(canonical);
  if (typeof result === 'string' && /^[a-f0-9]{64}$/.test(result)) return result;
  throw new DomainError('IDEMPOTENCY_HASH_FAILED', 'Expected lowercase SHA-256 hex.');
}

export function buildRequestHash(request: HttpRequest): Promise<string>;
export function buildRequestHash(request: HttpRequest, sha256: SyncSha256): string;
export function buildRequestHash(request: HttpRequest, sha256?: SyncSha256): string | Promise<string> {
  return fingerprint([(request.method ?? '').toUpperCase(), canonicalizePath(request.path),
    canonicalizeQuery(request.query), canonicalizeBody(request)], sha256);
}

export function buildGraphqlRequestHash(request: GraphqlRequest): Promise<string>;
export function buildGraphqlRequestHash(request: GraphqlRequest, sha256: SyncSha256): string;
export function buildGraphqlRequestHash(request: GraphqlRequest, sha256?: SyncSha256): string | Promise<string> {
  return fingerprint([(request.operation ?? 'mutation').toLowerCase(), request.fieldName ?? '',
    stableStringify(withoutKey(request.args, true) ?? {})], sha256);
}

export function serializeResponseForStorage(
  body: unknown, capBytes: number = MAX_STORED_RESPONSE_BYTES,
): { stored?: JsonData; dropped: boolean } {
  if (body === undefined || body === null) return { dropped: false };
  if (!Number.isSafeInteger(capBytes) || capBytes < 0) return { dropped: true };
  try {
    const serialized = JSON.stringify(body);
    if (serialized === undefined || new TextEncoder().encode(serialized).length > capBytes) return { dropped: true };
    return { stored: JSON.parse(serialized) as JsonData, dropped: false };
  } catch {
    return { dropped: true };
  }
}

export function clampRetentionSeconds(seconds?: number): number | undefined {
  if (typeof seconds !== 'number' || !Number.isFinite(seconds)) return undefined;
  return Math.min(MAX_RETENTION_SECONDS, Math.max(MIN_RETENTION_SECONDS, Math.floor(seconds)));
}

function iso(value?: Date | string): string | undefined {
  if (!value) return undefined;
  if (typeof value === 'string' && !/(?:Z|[+-]\d{2}:\d{2})$/i.test(value)) return undefined;
  const date = value instanceof Date ? value : new Date(value);
  return Number.isFinite(date.getTime()) ? date.toISOString() : undefined;
}

/** Before storage, EXECUTE permits a claim attempt only. Run work after the host obtains ownership. */
export function planIdempotentRequest(input: IIdempotencyPlanInput): IdempotencyPlan {
  if (isSafeMethod(input.method)) return { action: 'SKIP' };
  const key = normalizeIdempotencyKey(input.key);
  if (!key) return input.required ? { action: 'REQUIRE_KEY' } : { action: 'SKIP' };
  if (key.length < MIN_IDEMPOTENCY_KEY_LENGTH) return { action: 'INVALID_KEY', reason: 'too-short' };
  if (key.length > MAX_IDEMPOTENCY_KEY_LENGTH) return { action: 'INVALID_KEY', reason: 'too-long' };
  const { claim } = input;
  if (claim === undefined || claim?.outcome === 'CLAIMED') return { action: 'EXECUTE' };
  switch (claim?.outcome) {
    case 'REPLAYED':
      return { action: 'REPLAY', status: claim.response?.status ?? 200,
        body: claim.response?.body, replayedAt: iso(claim.record?.createdAt) };
    case 'REUSED_KEY':
      return { action: 'REUSED_KEY', expectedHashPrefix: hashPrefix(claim.record?.requestHash),
        actualHashPrefix: hashPrefix(input.requestHash) };
    default: {
      const delay = claim?.outcome === 'IN_FLIGHT' ? claim.retryAfterMs : undefined;
      return { action: 'IN_FLIGHT', retryAfterMs: typeof delay === 'number' && Number.isFinite(delay) ? Math.max(0, delay) : 0 };
    }
  }
}
