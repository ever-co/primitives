// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

export type Json = null | boolean | number | string | readonly Json[] | { readonly [key: string]: Json };

const maxDepth = 64;
/** A surrogate without its partner has no bytes in UTF-8. */
const loneSurrogate = /\p{Surrogate}/u;

function encode(value: unknown, depth: number): string | null {
  if (value === null || typeof value === 'boolean') return String(value);
  if (typeof value === 'string') return loneSurrogate.test(value) ? null : JSON.stringify(value);
  // A larger number is not exact in every reader.
  if (typeof value === 'number') return Math.abs(value) <= Number.MAX_SAFE_INTEGER ? JSON.stringify(value) : null;
  if (typeof value !== 'object' || depth === maxDepth) return null;
  if (Array.isArray(value)) {
    const items = Array.from(value, item => encode(item, depth + 1));
    return items.includes(null) ? null : '[' + items.join(',') + ']';
  }
  const prototype: unknown = Object.getPrototypeOf(value);
  if (prototype !== null && prototype !== Object.prototype) return null;
  const members: string[] = [];
  for (const key of Object.keys(value).sort()) {
    const item: unknown = (value as Record<string, unknown>)[key];
    if (item === undefined) continue;
    const name = encode(key, depth);
    const text = encode(item, depth + 1);
    if (name === null || text === null) return null;
    members.push(name + ':' + text);
  }
  return '{' + members.join(',') + '}';
}

/**
 * Write JSON in its one form: keys in the order of their UTF-16 code units, no spare space, UTF-8.
 * Null means that the value has no such form, for example a number that is not exact everywhere.
 * An object member that is undefined is left out.
 */
export function writeSortedJson(value: unknown): Uint8Array | null {
  const text = encode(value, 0);
  return text === null ? null : new TextEncoder().encode(text);
}

/** Read JSON only if it is written in its one form. Undefined stands for any other content. */
export function readSortedJson(bytes: Uint8Array): Json | undefined {
  try {
    const text = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true }).decode(bytes);
    const value = JSON.parse(text) as Json;
    return encode(value, 0) === text ? value : undefined;
  } catch {
    return undefined;
  }
}
