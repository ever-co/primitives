// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

/** Supplied by the host, never derived from the request or token. */
export interface AppScope {
  readonly issuer: string;
  readonly appId: string;
  readonly environment: string;
}

export interface AppIdentity {
  readonly iss: string;
  readonly aud: string;
  readonly sub: string;
  readonly kind: 'person' | 'service' | 'agent' | 'nobody';
  readonly act?: Readonly<{ kind: 'agent' | 'service'; sub: string }>;
  readonly email?: string;
  readonly email_verified?: boolean;
  readonly name?: string;
  readonly picture?: string;
  readonly roles: readonly string[];
  readonly wks: string;
  readonly env: string;
  readonly sid?: string;
  readonly release?: string;
  readonly iat: number;
  readonly nbf: number;
  readonly exp: number;
  readonly jti: string;
}

export type IdentityCheck =
  | { readonly ok: true; readonly identity: AppIdentity }
  | { readonly ok: false; readonly code: 'invalid_identity' | 'unknown_key' };

const invalid = Object.freeze({ ok: false, code: 'invalid_identity' } as const);

function record(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function text(value: unknown): value is string {
  return typeof value === 'string' && value.trim().length > 0;
}

function subject(value: unknown): value is string {
  return text(value) && !value.includes('@');
}

function seconds(value: unknown): value is number {
  return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0;
}

function decode(value: string) {
  if (!/^[\w-]+$/.test(value)) throw new Error('Invalid base64url');
  const standard = value.replaceAll('-', '+').replaceAll('_', '/');
  const bytes = atob(standard);
  if (btoa(bytes).replace(/=+$/, '') !== standard) throw new Error('Noncanonical base64url');
  return Uint8Array.from(bytes, (c) => c.charCodeAt(0));
}

function parse(part: string): unknown {
  return JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(decode(part)));
}

function validClaims(c: unknown, scope: AppScope, now: number): c is AppIdentity {
  if (
    !record(c) ||
    !seconds(now) ||
    !text(scope.issuer) ||
    !text(scope.appId) ||
    !text(scope.environment)
  )
    return false;
  if (
    !/^app_[A-Za-z0-9_-]{1,64}$/.test(scope.appId) ||
    !/^[A-Za-z0-9._:-]{1,128}$/.test(scope.environment)
  )
    return false;
  if (
    c.iss !== scope.issuer ||
    c.env !== scope.environment ||
    c.aud !== 'app:' + scope.appId + ':' + scope.environment
  )
    return false;
  if (
    !seconds(c.iat) ||
    !seconds(c.nbf) ||
    !seconds(c.exp) ||
    c.iat > now + 30 ||
    c.nbf > now + 30 ||
    c.nbf >= c.exp ||
    c.iat >= c.exp ||
    c.exp - c.iat > 120 ||
    now >= c.exp
  )
    return false;
  if (!subject(c.sub) || !text(c.jti) || !text(c.wks) || !Array.isArray(c.roles) || !c.roles.every(text))
    return false;
  if (c.kind !== 'person' && c.kind !== 'agent' && c.kind !== 'service' && c.kind !== 'nobody')
    return false;
  if ((c.kind === 'nobody') !== (c.sub === 'nobody')) return false;
  if (c.kind === 'nobody' && (c.roles.length || c.act !== undefined || c.sid !== undefined))
    return false;
  if (
    c.act !== undefined &&
    (!record(c.act) ||
      !subject(c.act.sub) ||
      c.act.sub === 'nobody' ||
      (c.act.kind !== 'agent' && c.act.kind !== 'service'))
  )
    return false;
  if (c.sid !== undefined && !text(c.sid)) return false;
  if (c.release !== undefined && (c.kind !== 'service' || !text(c.release))) return false;
  for (const key of ['email', 'name', 'picture']) {
    if (c[key] !== undefined && (c.kind !== 'person' || typeof c[key] !== 'string')) return false;
  }
  return c.email_verified === undefined || (typeof c.email_verified === 'boolean' && text(c.email));
}

/**
 * Verify a compact X-Ever-Identity against the gateway's public key set.
 * Supply Unix seconds. Only an unknown key warrants one fresh key-set lookup.
 */
export async function verifyAppIdentity(
  token: string,
  keySet: unknown,
  scope: AppScope,
  now: number,
): Promise<IdentityCheck> {
  try {
    if (typeof token !== 'string' || token.length > 16384) return invalid;
    const [head, payload, signature, extra] = token.split('.');
    if (!head || !payload || !signature || extra !== undefined) return invalid;
    const header = parse(head);
    if (
      !record(header) ||
      header.typ !== 'ever-identity+jwt' ||
      header.alg !== 'ES256' ||
      !text(header.kid) ||
      Object.keys(header).some((k) => !['alg', 'typ', 'kid'].includes(k))
    )
      return invalid;
    const bytes = decode(signature);
    if (bytes.length !== 64 || !record(keySet) || !Array.isArray(keySet.keys)) return invalid;
    const candidates = keySet.keys.filter((k) => record(k) && k.kid === header.kid);
    if (candidates.length === 0) return { ok: false, code: 'unknown_key' };
    const key: unknown = candidates[0];
    if (
      candidates.length !== 1 ||
      !record(key) ||
      key.kty !== 'EC' ||
      key.crv !== 'P-256' ||
      key.alg !== 'ES256' ||
      key.use !== 'sig' ||
      'd' in key ||
      !text(key.x) ||
      !text(key.y) ||
      decode(key.x).length !== 32 ||
      decode(key.y).length !== 32
    )
      return invalid;
    const subtle = globalThis.crypto.subtle;
    const publicKey = await subtle.importKey('jwk', key, { name: 'ECDSA', namedCurve: 'P-256' }, false, [
      'verify',
    ]);
    const valid = await subtle.verify(
      { name: 'ECDSA', hash: 'SHA-256' },
      publicKey,
      bytes,
      new TextEncoder().encode(head + '.' + payload),
    );
    if (!valid) return invalid;
    const identity = parse(payload);
    if (!validClaims(identity, scope, now)) return invalid;
    Object.freeze(identity.roles);
    if (identity.act) Object.freeze(identity.act);
    return { ok: true, identity: Object.freeze(identity) };
  } catch {
    // Refuse malformed JSON, unsuitable keys and unsupported crypto without exposing request data.
    return invalid;
  }
}
