// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

const alphabet = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567';
type Bytes = Uint8Array<ArrayBuffer>;
export type EntropySource = (size: number) => Uint8Array;

export const TOTP_PERIOD_SECONDS = 30;
export const TOTP_DIGITS = 6;
export const TOTP_SECRET_BYTES = 20;
export const RECOVERY_CODE_COUNT = 10;
const maxRecoveryCodes = 100;

function bytes(value: unknown): value is Uint8Array {
  return ArrayBuffer.isView(value) && Object.prototype.toString.call(value) === '[object Uint8Array]';
}

function draw(source: EntropySource, size: number): Uint8Array {
  try {
    const value = source(size);
    if (bytes(value) && value.length === size) return value;
  } catch {
    // The host error might include private material.
  }
  throw new DomainError('OTP_ENTROPY_FAILED', 'Fresh random bytes are required.');
}

export function encodeBase32(input: Uint8Array): string {
  if (!bytes(input)) throw new DomainError('OTP_INVALID_BYTES', 'Expected unsigned bytes.');
  let rest = 0;
  let width = 0;
  let output = '';
  for (const byte of input) {
    rest = (rest << 8) | byte;
    width += 8;
    while (width >= 5) {
      width -= 5;
      output += alphabet[(rest >>> width) & 31];
    }
    rest &= (1 << width) - 1;
  }
  return width === 0 ? output : output + alphabet[rest << (5 - width)];
}

function badEncoding(): never {
  throw new DomainError('OTP_INVALID_BASE32', 'Invalid Base32 encoding.');
}

export function decodeBase32(input: string): Bytes {
  if (typeof input !== 'string') return badEncoding();
  const compact = input.replaceAll(' ', '');
  if (!/^[a-zA-Z2-7]*={0,6}$/.test(compact)) return badEncoding();
  const symbols = compact.replace(/=+$/, '').toUpperCase();
  const size = Math.floor(symbols.length * 5 / 8);
  if (Math.ceil(size * 8 / 5) !== symbols.length ||
      (compact.length !== symbols.length && compact.length % 8 !== 0)) return badEncoding();
  const result = new Uint8Array(size);
  let rest = 0;
  let width = 0;
  let index = 0;
  for (const symbol of symbols) {
    rest = (rest << 5) | alphabet.indexOf(symbol);
    width += 5;
    if (width >= 8) {
      width -= 8;
      result[index++] = rest >>> width;
      rest &= (1 << width) - 1;
    }
  }
  if (rest !== 0) return badEncoding();
  return result;
}

export function generateTotpSecret(source: EntropySource): string {
  return encodeBase32(draw(source,TOTP_SECRET_BYTES));
}

function seed(input: string): Bytes {
  if (typeof input === 'string' && input.length <= 256) {
    const value = decodeBase32(input);
    if (value.length >= 16 && value.length <= 64) return value;
  }
  throw new DomainError('OTP_INVALID_SEED', 'Invalid authenticator seed length.');
}

export interface Enrollment {
  readonly issuer: string;
  readonly accountName: string;
  readonly secret: string;
}

function label(value: string): string {
  if (typeof value === 'string' && !/[\x00-\x1f\x7f-\x9f]/.test(value)) {
    const part = value.replaceAll(':', '').trim();
    if (part) {
      try {
        return encodeURIComponent(part);
      } catch {
        // Invalid Unicode must never reach the enrollment address.
      }
    }
  }
  throw new DomainError('OTP_INVALID_LABEL', 'Expected an issuer and account label.');
}

/** Treat the returned enrollment URI as sensitive data. */
export function buildOtpauthUrl(input: Enrollment): string {
  const issuer = label(input?.issuer);
  const account = label(input.accountName);
  const secret = encodeBase32(seed(input.secret));
  return 'otpauth://totp/' + issuer + ':' + account + '?secret=' + secret +
    '&issuer=' + issuer + '&algorithm=SHA1&digits=6&period=30';
}

export function timeStepAt(epochMs: number): number {
  if (!Number.isSafeInteger(epochMs) || epochMs < 0) {
    throw new DomainError('OTP_INVALID_TIME', 'Expected a nonnegative millisecond timestamp.');
  }
  return Number(BigInt(epochMs) / 30_000n);
}

function compactInput(input: string | null | undefined): string {
  return typeof input === 'string' && input.length <= 256 ? input.replace(/[\s-]/g, '') : '';
}

export function normalizeTotpCode(input: string | null | undefined): string {
  const value = compactInput(input);
  return /^[0-9]{6}$/.test(value) ? value : '';
}

function differs(left: string, right: string): number {
  let diff = left.length ^ right.length;
  for (let i = 0; i < left.length; i++) diff |= left.charCodeAt(i) ^ right.charCodeAt(i);
  return diff;
}

async function checkStep(key: CryptoKey, step: number, input: string): Promise<boolean> {
  const counter = new DataView(new ArrayBuffer(8));
  counter.setBigUint64(0, BigInt(step), false);
  const signed = await globalThis.crypto.subtle.sign('HMAC', key, counter.buffer);
  const mac = new DataView(signed);
  const start = mac.getUint8(19) & 15;
  const truncated = mac.getUint32(start, false) & 0x7fff_ffff;
  const expected = String(truncated % 1_000_000).padStart(TOTP_DIGITS, '0');
  return differs(expected,input) === 0;
}

/** Consume the matching step with an atomic conditional write before granting access. */
export async function matchingTimeStep(
  secret: string, input: string | null | undefined, epochMs: number, lastAccepted: number | null = null,
): Promise<number | null> {
  const code = normalizeTotpCode(input);
  if (!code || (lastAccepted !== null && (!Number.isSafeInteger(lastAccepted) || lastAccepted < 0))) return null;
  try {
    const current = timeStepAt(epochMs);
    const key = await globalThis.crypto.subtle.importKey('raw', seed(secret),
      { name: 'HMAC', hash: 'SHA-1' }, false, ['sign']);
    let matched: number | null = null;
    for (const step of [current,current-1,current+1]) {
      if (step < 0) continue;
      const valid = await checkStep(key,step,code);
      if (valid && matched === null) matched = step;
    }
    return matched !== null && (lastAccepted === null || matched > lastAccepted) ? matched : null;
  } catch {
    return null;
  }
}

export function generateRecoveryCodes(source: EntropySource, count = RECOVERY_CODE_COUNT): string[] {
  if (!Number.isSafeInteger(count) || count < 1 || count > maxRecoveryCodes) {
    throw new DomainError('OTP_INVALID_COUNT', 'Invalid recovery code count.');
  }
  const output = new Set<string>();
  for (let i = 0; i < count; i++) {
    const value = encodeBase32(draw(source,10));
    const groups = [0,4,8,12].map(offset => value.slice(offset,offset+4));
    output.add(groups.join('-'));
    if (output.size !== i+1) throw new DomainError('OTP_ENTROPY_FAILED', 'Repeated recovery code.');
  }
  return [...output];
}

export function normalizeRecoveryCode(input: string | null | undefined): string {
  const value = compactInput(input);
  return /^[a-zA-Z2-7]{16}$/.test(value) ? value.toUpperCase() : '';
}

export async function hashRecoveryCode(input: string): Promise<string> {
  const value = normalizeRecoveryCode(input);
  if (!value) throw new DomainError('OTP_INVALID_RECOVERY', 'Invalid recovery code.');
  try {
    const digest = await globalThis.crypto.subtle.digest('SHA-256', new TextEncoder().encode(value));
    return Array.from(new Uint8Array(digest), byte => byte.toString(16).padStart(2,'0')).join('');
  } catch {
    throw new DomainError('OTP_DIGEST_FAILED', 'Recovery digest unavailable.');
  }
}

/** Return a digest for atomic removal within the caller's current enrollment. */
export async function findRecoveryCodeHash(
  hashes: readonly string[], input: string | null | undefined,
): Promise<string | null> {
  const value = normalizeRecoveryCode(input);
  if (!value || !Array.isArray(hashes) || !hashes.length || hashes.length > maxRecoveryCodes) return null;
  try {
    const snapshot: string[] = [];
    for (let i = 0; i < hashes.length; i++) {
      const digest: unknown = hashes[i];
      if (typeof digest !== 'string' || !/^[a-f0-9]{64}$/.test(digest)) return null;
      snapshot.push(digest);
    }
    const candidate = await hashRecoveryCode(value);
    let matches = 0;
    for (const digest of snapshot) matches += Number(differs(digest,candidate) === 0);
    return matches === 1 ? candidate : null;
  } catch {
    return null;
  }
}
