// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

export interface BoundEnvelope {
  readonly prefix: string;
  readonly source: string;
  readonly aad: Uint8Array;
}

export type EnvelopeFormat = 'packed' | 'prefixed' | 'url' | 'hex' | BoundEnvelope;

type Bytes = Uint8Array<ArrayBuffer>;
type Profile = Exclude<EnvelopeFormat, BoundEnvelope> | (Omit<BoundEnvelope, 'aad'> & { readonly aad: Bytes });
type Style = 'hex' | 'base64' | 'url';
interface Parts {
  readonly iv: Bytes;
  readonly tag: Bytes;
  readonly ciphertext: Bytes;
}

const prefix = 'enc::v1::';
const tagSize = 16;

function invalid(): never {
  throw new TypeError('Invalid envelope data.');
}

function snapshot(value: Uint8Array, size?: number): Bytes {
  if (!ArrayBuffer.isView(value) || Object.prototype.toString.call(value) !== '[object Uint8Array]' ||
      (size !== undefined && value.byteLength !== size)) invalid();
  return new Uint8Array(value);
}

function profile(format: EnvelopeFormat): Profile {
  if (format === 'packed' || format === 'prefixed' || format === 'url' || format === 'hex') return format;
  if (!format || typeof format !== 'object') invalid();
  const { prefix: label, source, aad } = format;
  const valid = (value: string) => typeof value === 'string' && /^[a-zA-Z0-9_-]+$/.test(value);
  if (!valid(label) || !valid(source)) invalid();
  const context = snapshot(aad);
  if (!context.length) invalid();
  return { prefix: label, source, aad: context };
}

function concat(...parts: Bytes[]): Bytes {
  const result = new Uint8Array(parts.reduce((size, part) => size + part.length, 0));
  let offset = 0;
  for (const part of parts) {
    result.set(part, offset);
    offset += part.length;
  }
  return result;
}

function encode(bytes: Bytes, style: Style): string {
  if (style === 'hex') {
    let hex = '';
    for (const byte of bytes) hex += byte.toString(16).padStart(2, '0');
    return hex;
  }
  // Align chunk boundaries to whole base64 groups. Only the last one may need padding.
  const chunks: string[] = [];
  const step = 3 * 4096;
  for (let i = 0; i < bytes.length; i += step) {
    chunks.push(btoa(String.fromCharCode(...bytes.subarray(i, i + step))));
  }
  const value = chunks.join('');
  return style === 'base64' ? value : value.replaceAll('+', '-').replaceAll('/', '_').replace(/={1,2}$/, '');
}

function decode(value: string, style: Style): Bytes {
  if (style === 'hex') {
    if (value.length % 2 !== 0 || /[^a-f0-9]/.test(value)) invalid();
    const out = new Uint8Array(value.length / 2);
    for (let i = 0; i < out.length; i++) out[i] = Number.parseInt(value.slice(i * 2, i * 2 + 2), 16);
    return out;
  }
  const raw = style === 'url' ? value.replaceAll('-', '+').replaceAll('_', '/') : value;
  const binary = atob(raw);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i++) bytes[i] = binary.charCodeAt(i);
  if (encode(bytes, style) !== value) invalid();
  return bytes;
}

function pack(parts: Parts, format: Profile): string {
  const { iv, tag, ciphertext } = parts;
  if (typeof format === 'object') {
    return [format.prefix, format.source, encode(iv, 'url'), encode(tag, 'url'), encode(ciphertext, 'url')].join(':');
  }
  if (format === 'hex') return [encode(iv, 'hex'), encode(tag, 'hex'), encode(ciphertext, 'hex')].join(':');
  const body = encode(concat(iv, tag, ciphertext), format === 'url' ? 'url' : 'base64');
  return format === 'prefixed' ? prefix + body : body;
}

function unpack(value: string, format: Profile): Parts {
  if (typeof value !== 'string') invalid();
  if (typeof format === 'object' || format === 'hex') {
    const fields = value.split(':', 6);
    if (typeof format === 'object' && (fields.shift() !== format.prefix || fields.shift() !== format.source)) invalid();
    const [nonce, auth, payload] = fields;
    if (fields.length !== 3 || !nonce || !auth || payload === undefined) invalid();
    const style = format === 'hex' ? 'hex' : 'url';
    const iv = decode(nonce, style);
    const tag = decode(auth, style);
    if (iv.length !== (format === 'hex' ? 16 : 12) || tag.length !== tagSize) invalid();
    return { iv, tag, ciphertext: decode(payload, style) };
  }
  if (format === 'prefixed' && !value.startsWith(prefix)) invalid();
  const body = format === 'prefixed' ? value.slice(prefix.length) : value;
  const raw = decode(body, format === 'url' ? 'url' : 'base64');
  if (raw.length < 12 + tagSize) invalid();
  return { iv: raw.subarray(0, 12), tag: raw.subarray(12, 12 + tagSize), ciphertext: raw.subarray(12 + tagSize) };
}

function params(iv: Bytes, format: Profile): AesGcmParams {
  const base = { name: 'AES-GCM', iv, tagLength: tagSize * 8 };
  return typeof format === 'object' ? { ...base, additionalData: format.aad } : base;
}

/** Supply a fresh nonce for every seal under this key, including retries. */
export async function sealEnvelope(
  plaintext: Uint8Array, key: Uint8Array, nonce: Uint8Array, format: EnvelopeFormat,
): Promise<string> {
  try {
    const selected = profile(format);
    const iv = snapshot(nonce, selected === 'hex' ? 16 : 12);
    const body = snapshot(plaintext);
    const subtle = globalThis.crypto.subtle;
    const secret = await subtle.importKey('raw', snapshot(key, 32), 'AES-GCM', false, ['encrypt']);
    const result = new Uint8Array(await subtle.encrypt(params(iv, selected), secret, body));
    return pack({ iv, tag: result.subarray(-tagSize), ciphertext: result.subarray(0, -tagSize) }, selected);
  } catch {
    throw new DomainError('ENVELOPE_SEAL_FAILED', 'Could not seal the value.');
  }
}

/** Open only the expected format and context. Fail closed on any mismatch. */
export async function openEnvelope(value: string, key: Uint8Array, format: EnvelopeFormat): Promise<Uint8Array> {
  try {
    const selected = profile(format);
    const { iv, tag, ciphertext } = unpack(value, selected);
    const subtle = globalThis.crypto.subtle;
    const secret = await subtle.importKey('raw', snapshot(key, 32), 'AES-GCM', false, ['decrypt']);
    return new Uint8Array(await subtle.decrypt(params(iv, selected), secret, concat(ciphertext, tag)));
  } catch {
    throw new DomainError('ENVELOPE_OPEN_FAILED', 'Could not open the value.');
  }
}
