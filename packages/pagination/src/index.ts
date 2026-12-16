// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

export const CURSOR_MAX_LENGTH = 512;
export const KEYSET_DEFAULT_LIMIT = 200;
export const KEYSET_MAX_LIMIT = 500;

export interface SortKey {
  readonly field: string;
  readonly direction: 'ASC' | 'DESC';
}

export interface CursorPayload {
  readonly sortValue: string;
  readonly id: string;
  readonly fingerprint?: string;
}

export interface KeysetPosition {
  /** Database timestamp text. Retain the original fractional precision. */
  readonly updatedAt: string;
  readonly id: string;
}

function invalid(): never {
  throw new DomainError('QUERY_CURSOR_INVALID', 'Invalid page cursor.');
}

function validation(): never {
  throw new DomainError('VALIDATION_FAILED', 'Invalid row position.');
}

function encodeText(text: string): string {
  if (text.length > CURSOR_MAX_LENGTH) validation();
  const bytes = new TextEncoder().encode(text);
  // Preserve a leading U+FEFF and reject lossy replacement of unmatched surrogate halves.
  if (new TextDecoder('utf-8', { ignoreBOM: true }).decode(bytes) !== text) validation();
  const token = btoa(String.fromCharCode(...bytes)).replaceAll('+', '-').replaceAll('/', '_').replace(/=+$/, '');
  if (token.length > CURSOR_MAX_LENGTH) validation();
  return token;
}

function decodeText(token: unknown): string {
  if (typeof token !== 'string' || token.length > CURSOR_MAX_LENGTH || !/^[a-zA-Z0-9_-]+$/.test(token)) invalid();
  try {
    const binary = atob(token.replaceAll('-', '+').replaceAll('_', '/'));
    const bytes = Uint8Array.from(binary, char => char.charCodeAt(0));
    const text = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true }).decode(bytes);
    if (encodeText(text) !== token) invalid();
    return text;
  } catch {
    return invalid();
  }
}

function escapePart(value: string): string {
  return value.replaceAll('%', '%25').replaceAll('|', '%7C');
}

function unescapePart(value: string): string {
  const part = value.replaceAll('%7C', '|').replaceAll('%25', '%');
  if (escapePart(part) !== value) invalid();
  return part;
}

function scalar(value: unknown): string {
  if (typeof value === 'string') {
    if (value.length > CURSOR_MAX_LENGTH) validation();
    return value;
  }
  if (typeof value === 'bigint' || typeof value === 'boolean' || (typeof value === 'number' && Number.isFinite(value))) {
    return String(value);
  }
  return validation();
}

function sortText(value: unknown): string {
  if (value === null || value === undefined) return '';
  if (value instanceof Date) {
    if (!Number.isFinite(value.getTime())) validation();
    return value.toISOString();
  }
  return scalar(value);
}

/** Opaque row positions. A fingerprint detects a changed order and does not authenticate a caller. */
export class CursorCodec {
  static encode(sortValue: unknown, id: unknown, sort?: readonly SortKey[]): string {
    const identifier = scalar(id);
    if (!identifier) validation();
    const parts = [escapePart(sortText(sortValue)), escapePart(identifier)];
    if (sort !== undefined) parts.push(CursorCodec.fingerprint(sort));
    return encodeText(parts.join('|'));
  }

  static decode(cursor: unknown): CursorPayload {
    const parts = decodeText(cursor).split('|');
    if ((parts.length !== 2 && parts.length !== 3) || !parts[1]) invalid();
    const sortValue = unescapePart(parts[0]!);
    const id = unescapePart(parts[1]);
    const fingerprint = parts[2];
    if (fingerprint === undefined) return { sortValue, id };
    if (!/^[0-9a-f]{8}$/.test(fingerprint)) invalid();
    return { sortValue, id, fingerprint };
  }

  static decodeForSort(cursor: unknown, sort: readonly SortKey[]): CursorPayload {
    const value = CursorCodec.decode(cursor);
    if (value.fingerprint !== undefined && value.fingerprint !== CursorCodec.fingerprint(sort)) {
      throw new DomainError('QUERY_CURSOR_SORT_MISMATCH', 'The cursor belongs to a different sort.');
    }
    return value;
  }

  static fingerprint(sort: readonly SortKey[] | undefined): string {
    if (sort === undefined) return '00000000';
    if (!Array.isArray(sort)) validation();
    const fields: string[] = [];
    for (const key of sort) {
      if (!key || typeof key.field !== 'string' || !key.field || key.field.includes(',') ||
          key.field.startsWith('-') || (key.direction !== 'ASC' && key.direction !== 'DESC')) validation();
      fields.push((key.direction === 'DESC' ? '-' : '') + key.field);
    }
    if (!fields.length) return '00000000';
    const wire = fields.join(',');
    let hash = 0x811c9dc5;
    for (let i = 0; i < wire.length; i++) hash = Math.imul(hash ^ wire.charCodeAt(i), 0x01000193);
    return (hash >>> 0).toString(16).padStart(8, '0');
  }
}

const uuid = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;
const stamp = /^(\d{4})-(\d{2})-(\d{2}) (?:[01]\d|2[0-3]):[0-5]\d:[0-5]\d(?:\.\d{1,6})?$/;

function validTimestamp(value: unknown): value is string {
  if (typeof value !== 'string') return false;
  const match = stamp.exec(value);
  if (!match) return false;
  const year = Number(match[1]);
  const month = Number(match[2]);
  const day = Number(match[3]);
  const leap = year % 4 === 0 && (year % 100 !== 0 || year % 400 === 0);
  const max = [0, 31, leap ? 29 : 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][month] ?? 0;
  return year > 0 && day >= 1 && day <= max;
}

export function encodeKeysetCursor(position: KeysetPosition): string {
  if (!position || !validTimestamp(position.updatedAt) || typeof position.id !== 'string' || !uuid.test(position.id)) {
    validation();
  }
  return encodeText(JSON.stringify({ v: 1, u: position.updatedAt, i: position.id }));
}

export function decodeKeysetCursor(token: unknown): KeysetPosition {
  const raw = decodeText(token);
  let row: { v?: unknown; u?: unknown; i?: unknown } | null;
  try { row = JSON.parse(raw); } catch { return invalid(); }
  if (row?.v !== 1 || !validTimestamp(row.u) || typeof row.i !== 'string' || !uuid.test(row.i)) invalid();
  const position = { updatedAt: row.u, id: row.i };
  if (encodeKeysetCursor(position) !== token) invalid();
  return position;
}

export function keysetLimit(limit: number | null | undefined): number {
  return typeof limit === 'number' && Number.isFinite(limit)
    ? Math.max(1, Math.min(KEYSET_MAX_LIMIT, Math.trunc(limit)))
    : KEYSET_DEFAULT_LIMIT;
}
