// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

export type AdvisoryLockErrorCode =
  | 'LOCK_DOMAIN_INVALID'
  | 'LOCK_MEMBER_INVALID'
  | 'LOCK_REGISTRY_VERSION_UNSUPPORTED'
  | 'LOCK_REGISTRY_SEED_INVALID'
  | 'LOCK_REGISTRY_PRODUCT_DUPLICATE'
  | 'LOCK_REGISTRY_DOMAIN_DUPLICATE'
  | 'LOCK_REGISTRY_RANGE_INVALID'
  | 'LOCK_REGISTRY_RANGE_OVERLAP'
  | 'LOCK_REGISTRY_KEY_OUTSIDE_RANGE'
  | 'LOCK_REGISTRY_DOMAIN_UNKNOWN'
  | 'LOCK_KEY_SPACE_MISMATCH';

export class AdvisoryLockError extends DomainError<AdvisoryLockErrorCode> {
  constructor(code: AdvisoryLockErrorCode) {
    super(code, messages[code]);
    this.name = 'AdvisoryLockError';
  }
}

const messages: Record<AdvisoryLockErrorCode, string> = {
  LOCK_DOMAIN_INVALID: 'Expected a lowercase domain name.',
  LOCK_MEMBER_INVALID: 'Expected a bounded member name.',
  LOCK_REGISTRY_VERSION_UNSUPPORTED: 'The registry names a layout this package does not read.',
  LOCK_REGISTRY_SEED_INVALID: 'Expected one non-zero seed as 16 hex digits.',
  LOCK_REGISTRY_PRODUCT_DUPLICATE: 'A product is listed twice in the registry.',
  LOCK_REGISTRY_DOMAIN_DUPLICATE: 'One domain has one owner.',
  LOCK_REGISTRY_RANGE_INVALID: 'A pair key range is empty or outside 32-bit integers.',
  LOCK_REGISTRY_RANGE_OVERLAP: 'Two products were allocated pair key ranges that overlap.',
  LOCK_REGISTRY_KEY_OUTSIDE_RANGE: 'A pair domain asks for a key1 outside its product range.',
  LOCK_REGISTRY_DOMAIN_UNKNOWN: 'This domain is not in the published key-space registry.',
  LOCK_KEY_SPACE_MISMATCH: 'This key space is not registered for the domain.'
};

export const NAME_SEPARATOR = ':';
export const MAX_DOMAIN_BYTES = 32;
export const MAX_MEMBER_BYTES = 512;
export const REGISTRY_VERSION = 1;
export const SEED_HEX_LEN = 16;

export type KeySpace = 'bigint' | 'pair';

export interface RegisteredProduct {
  readonly name: string;
  /** Inclusive `key1` range this product may use for a legacy two-integer advisory lock. */
  readonly pairRange: readonly [number, number];
}

export interface RegisteredDomain {
  readonly name: string;
  readonly space: KeySpace;
  /** The allocated `key1` of a `pair` domain; null for a `bigint` domain. */
  readonly key1: number | null;
  readonly product: string;
}

export interface DomainRegistry {
  /** The one database-scoped seed. A caller never supplies it. */
  readonly seed: bigint;
  readonly products: readonly RegisteredProduct[];
  /** Registered domains sorted by name. */
  readonly domains: readonly RegisteredDomain[];
}

const DOMAIN_PATTERN = /^[a-z][a-z0-9_]*$/;
const CONTROL = /\p{Cc}/u;
const SPACE = /\p{White_Space}/u;
const HEX = /^[0-9a-f]{16}$/;

const encoder = new TextEncoder();

function checkDomain(name: unknown): string {
  if (typeof name !== 'string' || !DOMAIN_PATTERN.test(name) || name.length > MAX_DOMAIN_BYTES) {
    throw new AdvisoryLockError('LOCK_DOMAIN_INVALID');
  }
  return name;
}

function checkMember(name: unknown): string {
  if (typeof name !== 'string') throw new AdvisoryLockError('LOCK_MEMBER_INVALID');
  const bytes = encoder.encode(name);
  if (bytes.length === 0 || bytes.length > MAX_MEMBER_BYTES) throw new AdvisoryLockError('LOCK_MEMBER_INVALID');
  if (CONTROL.test(name)) throw new AdvisoryLockError('LOCK_MEMBER_INVALID');
  if (SPACE.test(name[0] as string) || SPACE.test(name[name.length - 1] as string)) {
    throw new AdvisoryLockError('LOCK_MEMBER_INVALID');
  }
  return name;
}

/** The exact name the database is asked to hash for one member of one domain. */
export function lockName(domain: string, member: string): string {
  return `${checkDomain(domain)}${NAME_SEPARATOR}${checkMember(member)}`;
}

const MASK32 = 0xffffffffn;
const MASK64 = 0xffffffffffffffffn;
const GOLDEN = 0x9e3779b9n;
const INIT_BIAS = 3923095n;

const add32 = (x: bigint, y: bigint): bigint => (x + y) & MASK32;
const sub32 = (x: bigint, y: bigint): bigint => (x - y) & MASK32;
const rot32 = (x: bigint, k: number): bigint => {
  const shift = BigInt(k);
  return ((x << shift) | (x >> (32n - shift))) & MASK32;
};

function mix(state: [bigint, bigint, bigint]): void {
  let [a, b, c] = state;
  a = sub32(a, c);
  a ^= rot32(c, 4);
  c = add32(c, b);
  b = sub32(b, a);
  b ^= rot32(a, 6);
  a = add32(a, c);
  c = sub32(c, b);
  c ^= rot32(b, 8);
  b = add32(b, a);
  a = sub32(a, c);
  a ^= rot32(c, 16);
  c = add32(c, b);
  b = sub32(b, a);
  b ^= rot32(a, 19);
  a = add32(a, c);
  c = sub32(c, b);
  c ^= rot32(b, 4);
  b = add32(b, a);
  state[0] = a & MASK32;
  state[1] = b & MASK32;
  state[2] = c & MASK32;
}

function finalMix(state: [bigint, bigint, bigint]): void {
  let [a, b, c] = state;
  c ^= b;
  c = sub32(c, rot32(b, 14));
  a ^= c;
  a = sub32(a, rot32(c, 11));
  b ^= a;
  b = sub32(b, rot32(a, 25));
  c ^= b;
  c = sub32(c, rot32(b, 16));
  a ^= c;
  a = sub32(a, rot32(c, 4));
  b ^= a;
  b = sub32(b, rot32(a, 14));
  c ^= b;
  c = sub32(c, rot32(b, 24));
  state[0] = a & MASK32;
  state[1] = b & MASK32;
  state[2] = c & MASK32;
}

const word = (bytes: Uint8Array, at: number): bigint =>
  BigInt(bytes[at] ?? 0) | (BigInt(bytes[at + 1] ?? 0) << 8n) | (BigInt(bytes[at + 2] ?? 0) << 16n) |
  (BigInt(bytes[at + 3] ?? 0) << 24n);

/** The last 11 bytes, exactly as the little-endian branch of `hash_bytes_extended` adds them. */
function tail(len: number, bytes: Uint8Array, offset: number, state: [bigint, bigint, bigint]): void {
  let [a, b, c] = state;
  if (len >= 8) {
    b = add32(b, word(bytes, offset + 4));
    a = add32(a, word(bytes, offset));
    if (len >= 9) c = add32(c, BigInt(bytes[offset + 8] as number) << 8n);
    if (len >= 10) c = add32(c, BigInt(bytes[offset + 9] as number) << 16n);
    if (len === 11) c = add32(c, BigInt(bytes[offset + 10] as number) << 24n);
    state[0] = a; state[1] = b; state[2] = c;
    return;
  }
  if (len >= 4) a = add32(a, word(bytes, offset));
  if (len === 5) b = add32(b, BigInt(bytes[offset + 4] as number));
  if (len === 6) b = add32(b, (BigInt(bytes[offset + 5] as number) << 8n) | BigInt(bytes[offset + 4] as number));
  if (len === 7) {
    b = add32(b, (BigInt(bytes[offset + 6] as number) << 16n) | (BigInt(bytes[offset + 5] as number) << 8n) |
      BigInt(bytes[offset + 4] as number));
  }
  if (len === 1) a = add32(a, BigInt(bytes[offset] as number));
  if (len === 2) a = add32(a, (BigInt(bytes[offset + 1] as number) << 8n) | BigInt(bytes[offset] as number));
  if (len === 3) {
    a = add32(a, (BigInt(bytes[offset + 2] as number) << 16n) | (BigInt(bytes[offset + 1] as number) << 8n) |
      BigInt(bytes[offset] as number));
  }
  state[0] = a; state[1] = b; state[2] = c;
}

/** `hash_bytes_extended(k, keylen, seed)` from `src/backend/common/hash/hashfn.c`, unsigned. */
export function hashBytesExtended(bytes: Uint8Array, seed: bigint): bigint {
  let len = bytes.length;
  const base = add32(add32(GOLDEN, BigInt(len)), INIT_BIAS);
  const state: [bigint, bigint, bigint] = [base, base, base];
  if (seed !== 0n) {
    state[0] = add32(state[0], (seed >> 32n) & MASK32);
    state[1] = add32(state[1], seed & MASK32);
    mix(state);
  }
  let offset = 0;
  while (len >= 12) {
    state[0] = add32(state[0], word(bytes, offset));
    state[1] = add32(state[1], word(bytes, offset + 4));
    state[2] = add32(state[2], word(bytes, offset + 8));
    mix(state);
    offset += 12;
    len -= 12;
  }
  tail(len, bytes, offset, state);
  finalMix(state);
  return ((state[1] << 32n) | state[2]) & MASK64;
}

/** `hashtextextended(text, seed)`: the signed 64-bit advisory key PostgreSQL would use. */
export function hashtextExtended(text: string, seed: bigint): bigint {
  const unsigned = hashBytesExtended(encoder.encode(text), seed);
  return unsigned >= 1n << 63n ? unsigned - (1n << 64n) : unsigned;
}

const asInt32 = (value: bigint): number => {
  const low = Number(value & 0xffffffffn);
  return low >= 0x80000000 ? low - 0x100000000 : low;
};

function readRegistry(text: string): unknown {
  let parsed: unknown;
  try {
    parsed = JSON.parse(text) as unknown;
  } catch {
    throw new AdvisoryLockError('LOCK_REGISTRY_VERSION_UNSUPPORTED');
  }
  return parsed;
}

const asRecord = (value: unknown): Record<string, unknown> =>
  typeof value === 'object' && value !== null && !Array.isArray(value) ? value as Record<string, unknown> : {};

/**
 * Reads the published key-space registry text. The refusals arrive in the same order as in the Rust
 * crate: layout version, then the seed, then each product, then each domain.
 */
export function loadRegistry(text: string): DomainRegistry {
  const document = asRecord(readRegistry(text));
  const version = document['version'];
  if (typeof version !== 'number' || version !== REGISTRY_VERSION) {
    throw new AdvisoryLockError('LOCK_REGISTRY_VERSION_UNSUPPORTED');
  }
  const seedText = document['seed'];
  if (typeof seedText !== 'string' || !HEX.test(seedText) || seedText === '0000000000000000') {
    throw new AdvisoryLockError('LOCK_REGISTRY_SEED_INVALID');
  }
  const entries = document['products'];
  if (!Array.isArray(entries) || entries.length === 0) {
    throw new AdvisoryLockError('LOCK_REGISTRY_PRODUCT_DUPLICATE');
  }
  const products: RegisteredProduct[] = [];
  const domains = new Map<string, RegisteredDomain>();
  for (const entry of entries) {
    const record = asRecord(entry);
    const name = checkDomain(record['product']);
    if (products.some(known => known.name === name)) throw new AdvisoryLockError('LOCK_REGISTRY_PRODUCT_DUPLICATE');
    const range = asRecord(record['pairRange']);
    const from = range['from'];
    const to = range['to'];
    const int32 = (value: unknown): value is number =>
      typeof value === 'number' && Number.isInteger(value) && value >= -0x80000000 && value <= 0x7fffffff;
    if (!int32(from) || !int32(to) || from > to || from === 0 || to === 0) {
      throw new AdvisoryLockError('LOCK_REGISTRY_RANGE_INVALID');
    }
    if (products.some(known => known.pairRange[0] <= to && from <= known.pairRange[1])) {
      throw new AdvisoryLockError('LOCK_REGISTRY_RANGE_OVERLAP');
    }
    products.push({ name, pairRange: [from, to] as const });
    const listed = record['domains'];
    if (!Array.isArray(listed)) continue;
    for (const item of listed) {
      const spec = asRecord(item);
      const domain = checkDomain(spec['name']);
      const space = spec['space'];
      if (space !== 'bigint' && space !== 'pair') throw new AdvisoryLockError('LOCK_KEY_SPACE_MISMATCH');
      let key1: number | null = null;
      if (space === 'pair') {
        const asked = spec['key1'];
        if (!int32(asked) || asked === 0 || asked < from || asked > to) {
          throw new AdvisoryLockError('LOCK_REGISTRY_KEY_OUTSIDE_RANGE');
        }
        key1 = asked;
      }
      if (domains.has(domain)) throw new AdvisoryLockError('LOCK_REGISTRY_DOMAIN_DUPLICATE');
      domains.set(domain, { name: domain, space, key1, product: name });
    }
  }
  return {
    seed: BigInt(`0x${seedText}`),
    products,
    domains: [...domains.values()].sort((left, right) => (left.name < right.name ? -1 : 1))
  };
}

function requireDomain(registry: DomainRegistry, domain: string, space: KeySpace): RegisteredDomain {
  checkDomain(domain);
  const entry = registry.domains.find(known => known.name === domain);
  if (!entry) throw new AdvisoryLockError('LOCK_REGISTRY_DOMAIN_UNKNOWN');
  if (entry.space !== space) throw new AdvisoryLockError('LOCK_KEY_SPACE_MISMATCH');
  return entry;
}

/** The bigint key of a registered member, derived with the published seed. */
export function deriveKey(domain: string, member: string, registry: DomainRegistry): bigint {
  requireDomain(registry, domain, 'bigint');
  return hashtextExtended(lockName(domain, member), registry.seed);
}

/** The legacy two-integer key of a registered `pair` member: the allocated `key1` and the low 32 bits. */
export function pairKeyFor(
  domain: string,
  member: string,
  registry: DomainRegistry
): { key1: number; key2: number } {
  const entry = requireDomain(registry, domain, 'pair');
  if (entry.key1 === null) throw new AdvisoryLockError('LOCK_REGISTRY_RANGE_INVALID');
  const hashed = hashtextExtended(lockName(domain, member), registry.seed);
  return { key1: entry.key1, key2: asInt32(hashed) };
}

/** The SQL that proves a derived key. */
export function sqlFor(domain: string, member: string, registry: DomainRegistry): string {
  requireDomain(registry, domain, 'bigint');
  return `SELECT hashtextextended('${lockName(domain, member)}', ${registry.seed});`;
}
