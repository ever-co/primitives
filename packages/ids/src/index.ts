// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD
import { DomainError } from '@ever-co/errors';

const ALPHABET = '0123456789ABCDEFGHJKMNPQRSTVWXYZ';
const MAX_TIMESTAMP = 281474976710655;

type Entropy = Uint8Array | readonly number[];

function validPrefix(prefix: string): boolean {
  return typeof prefix === 'string' && (prefix === '' || /^[a-z][a-z0-9]{0,31}$/.test(prefix));
}

function bytes(input: Entropy, size: number): Uint8Array {
  const invalid = () => new DomainError('ID_ENTROPY_INVALID', 'Expected ' + size + ' bytes');
  if ((!Array.isArray(input) && !(input instanceof Uint8Array)) || input.length !== size) {
    throw invalid();
  }
  // Snapshot each octet once, even for Buffer views and arrays with a custom iterator.
  const result = new Uint8Array(size);
  for (let i = 0; i < size; i++) {
    if (!Object.hasOwn(input, i)) throw invalid();
    const byte = input[i];
    if (typeof byte !== 'number' || !Number.isInteger(byte) || byte < 0 || byte > 255) throw invalid();
    result[i] = byte;
  }
  return result;
}

/** Construct a ULID with an optional lowercase prefix. Supply ten fresh random bytes. */
export function sortableId(timestampMs: number, entropy: Entropy, prefix = ''): string {
  if (!Number.isInteger(timestampMs) || timestampMs < 0 || timestampMs > MAX_TIMESTAMP) {
    throw new DomainError('ID_TIMESTAMP_INVALID', 'Expected an unsigned 48-bit millisecond timestamp');
  }
  if (!validPrefix(prefix)) throw new DomainError('ID_PREFIX_INVALID', 'Invalid identifier prefix');
  const octets = bytes(entropy, 10);
  let time = '';
  for (let i = 0; i < 10; i++) {
    time = ALPHABET.charAt(timestampMs % 32) + time;
    timestampMs = Math.floor(timestampMs / 32);
  }
  let result = prefix ? prefix + '_' + time : time;
  // Ten octets yield exactly sixteen digits. Retain only the unconsumed low bits.
  let buffer = 0;
  let bits = 0;
  for (const byte of octets) {
    buffer = (buffer << 8) | byte;
    bits += 8;
    while (bits >= 5) {
      bits -= 5;
      result += ALPHABET.charAt((buffer >>> bits) & 31);
    }
    buffer &= (1 << bits) - 1;
  }
  return result;
}

/** Match a canonical ULID with exactly the requested prefix, or no prefix by default. */
export function isSortableId(value: unknown, prefix = ''): boolean {
  if (typeof value !== 'string' || !validPrefix(prefix)) return false;
  const start = prefix ? prefix + '_' : '';
  return value.length === start.length + 26 && value.startsWith(start)
    && /^[0-7][0-9A-HJKMNP-TV-Z]{25}$/.test(value.slice(start.length));
}

/** Encode sixteen supplied random bytes with the UUIDv4 version and variant bits. */
export function uuidV4(entropy: Entropy): string {
  let result = '';
  for (const [i, byte] of bytes(entropy, 16).entries()) {
    if (i === 4 || i === 6 || i === 8 || i === 10) result += '-';
    const value = i === 6 ? (byte & 15) | 0x40 : i === 8 ? (byte & 63) | 0x80 : byte;
    result += value.toString(16).padStart(2, '0');
  }
  return result;
}

/** Accept only canonical lowercase UUIDv4 strings. */
export function isUuidV4(value: unknown): boolean {
  return typeof value === 'string' && value.length === 36
    && /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/.test(value);
}
