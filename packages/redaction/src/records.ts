// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const mask = '[REDACTED]';

export const REDACTED_HEADERS = Object.freeze([
  'authorization', 'proxy-authorization', 'cookie', 'set-cookie', 'x-api-key',
  'x-github-token', 'x-hub-signature-256', 'x-ever-works-signature', 'idempotency-key',
  'x-signature', 'x-ever-signature-256',
]);
export const REDACTED_BODY_FIELDS = Object.freeze([
  'password', 'token', 'accessToken', 'refreshToken', 'secret', 'apiKey', 'agentPayment',
  'webhookSecret', 'privateKey', 'clientSecret', 'signingKey', 'encryptedSettings',
  'webhookToken', 'installationToken',
]);

const headersToHide = new Set(REDACTED_HEADERS);
const fieldsToHide = new Set(REDACTED_BODY_FIELDS.map(name => name.toLowerCase()));
type HeaderValue = string | string[] | undefined;
type Headers = Record<string, HeaderValue>;

function copyHeader(value: unknown): HeaderValue {
  if (typeof value === 'string' || value === undefined) return value;
  if (!Array.isArray(value)) return mask;
  const output: string[] = [];
  for (let i = 0; i < value.length; i++) {
    const field = Object.getOwnPropertyDescriptor(value, i);
    if (!field || !('value' in field) || typeof field.value !== 'string') return mask;
    output.push(field.value);
  }
  return output;
}

export function redactHeaders(headers: Headers | undefined, extra: readonly string[] = []): Headers {
  if (!headers) return {};
  const hidden = new Set([...headersToHide, ...extra.map(k => k.toLowerCase())]);
  const entries = Object.keys(headers).map(name => {
    const field = Object.getOwnPropertyDescriptor(headers, name);
    if (!field || !('value' in field)) return [name, mask];
    const value: unknown = field.value;
    if (value !== undefined && hidden.has(name.toLowerCase())) return [name, mask];
    return [name, copyHeader(value)];
  });
  return Object.fromEntries(entries) as Headers;
}

/** Copy JSON data. Never evaluate accessor properties. Stop at cycles and excessive depth. */
export function redactBody(input: unknown): unknown {
  const seen = new WeakSet<object>();
  function visit(value: unknown, depth: number): unknown {
    if (value === null || value === undefined || typeof value === 'string' ||
        typeof value === 'number' || typeof value === 'boolean') return value;
    if (typeof value !== 'object' || depth >= 64 || seen.has(value)) return mask;
    const array = Array.isArray(value);
    const prototype: unknown = Object.getPrototypeOf(value);
    if (!array && prototype !== null && prototype !== Object.prototype) return mask;
    seen.add(value);
    const out: object = array ? [] : {};
    for (const key of Object.keys(value)) {
      const field = Object.getOwnPropertyDescriptor(value, key);
      const lower = key.toLowerCase();
      const sensitive = fieldsToHide.has(lower) || /secret|key|token|password/.test(lower);
      const child: unknown = sensitive || !field || !('value' in field) ? mask : visit(field.value, depth + 1);
      Object.defineProperty(out, key, { value: child, enumerable: true, writable: true, configurable: true });
    }
    return out;
  }
  return visit(input, 0);
}

/** Cover overlapping occurrences before replacing any ranges. Ignore literals shorter than four code units. */
export function redactString(value: string, secrets: readonly string[]): string {
  const ends = new Map<number, number>();
  for (const secret of new Set(secrets)) {
    if (!secret || secret.length < 4) continue;
    for (let at = value.indexOf(secret); at >= 0; at = value.indexOf(secret, at + 1)) {
      ends.set(at, Math.max(at + secret.length, ends.get(at) ?? 0));
    }
  }
  const parts: string[] = [];
  let end = 0;
  for (const [at, next] of [...ends].sort(([a], [b]) => a - b)) {
    if (at >= end) parts.push(value.slice(end, at), mask);
    end = Math.max(end, next);
  }
  parts.push(value.slice(end));
  return parts.join('');
}
