// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { conflicts, issue, pathReason, splitPath, type PackageIssue } from './paths.js';

export interface PackageFile {
  readonly path: string;
  readonly bytes: Uint8Array;
}

export interface ArchiveRules {
  /** The archive holds code, so every file except a WebAssembly module must be ASCII. */
  readonly code?: boolean;
}

/** What the signed head of a package says about an archive. */
export interface ArchiveFacts {
  readonly files: number;
  readonly bytes: number;
}

export type ArchiveWritten =
  | { readonly ok: true; readonly archive: Uint8Array }
  | { readonly ok: false; readonly issues: readonly PackageIssue[] };

export type ArchiveRead =
  | { readonly ok: true; readonly files: readonly PackageFile[] }
  | { readonly ok: false; readonly issue: PackageIssue };

const block = 512;
const end = 2 * block;
const maxSize = 0o77777777777;
const encoder = new TextEncoder();

function compare(a: Uint8Array, b: Uint8Array): number {
  const length = Math.min(a.length, b.length);
  for (let index = 0; index < length; index++) {
    if (a[index] !== b[index]) return a[index]! - b[index]!;
  }
  return a.length - b.length;
}

function padded(size: number): number {
  return Math.ceil(size / block) * block;
}

/** The only head an entry may have: an ordinary file, mode 0644, owner 0, time 0. */
function head(path: Uint8Array, size: number): Uint8Array {
  const [prefix, name] = splitPath(path)!;
  const bytes = new Uint8Array(block);
  const octal = (value: number, digits: number) => value.toString(8).padStart(digits, '0');
  const put = (at: number, text: string) => bytes.set(encoder.encode(text), at);
  bytes.set(name);
  put(100, '0000644');
  put(108, '0000000');
  put(116, '0000000');
  put(124, octal(size, 11));
  put(136, '00000000000');
  put(148, ' '.repeat(8));
  put(156, '0');
  put(257, 'ustar\0' + '00');
  put(329, '0000000');
  put(337, '0000000');
  bytes.set(prefix, 345);
  put(148, octal(bytes.reduce((sum, byte) => sum + byte, 0), 6) + '\0 ');
  return bytes;
}

function isCode(bytes: Uint8Array): boolean {
  const module = bytes[0] === 0 && bytes[1] === 0x61 && bytes[2] === 0x73 && bytes[3] === 0x6d;
  return module || bytes.every(byte => byte < 0x80);
}

/** Write files as one archive. The same files give the same bytes in any order and on any system. */
export function writeArchive(files: readonly PackageFile[], rules: ArchiveRules = {}): ArchiveWritten {
  const entries = files.map(({ path, bytes }) => ({ path, bytes, name: encoder.encode(path) }))
    .sort((a, b) => compare(a.name, b.name));
  const twice = new Set(conflicts(entries.map(entry => entry.path)));
  const issues = entries.flatMap(({ path, bytes }, index) => {
    const reason = pathReason(path);
    return [
      ...(reason ? [issue(reason, path)] : []),
      ...(twice.has(index) ? [issue('path_twice', path)] : []),
      ...(bytes.length > maxSize ? [issue('archive_form', path)] : []),
      ...(rules.code && !isCode(bytes) ? [issue('not_ascii', path)] : []),
    ];
  });
  if (issues.length) return Object.freeze({ ok: false, issues: Object.freeze(issues) });

  const archive = new Uint8Array(entries.reduce((sum, { bytes }) => sum + block + padded(bytes.length), end));
  let at = 0;
  for (const { name, bytes } of entries) {
    archive.set(head(name, bytes.length), at);
    archive.set(bytes, at + block);
    at += block + padded(bytes.length);
  }
  return Object.freeze({ ok: true, archive });
}

function field(bytes: Uint8Array): Uint8Array {
  const at = bytes.indexOf(0);
  return at < 0 ? bytes : bytes.subarray(0, at);
}

function pathOf(entry: Uint8Array): string | null {
  const name = field(entry.subarray(0, 100));
  const prefix = field(entry.subarray(345, 500));
  try {
    const decode = (bytes: Uint8Array) => new TextDecoder('utf-8', { fatal: true, ignoreBOM: true }).decode(bytes);
    return (prefix.length ? decode(prefix) + '/' : '') + decode(name);
  } catch {
    return null;
  }
}

/**
 * Read an archive that nobody has checked yet. It is refused unless it is exactly what `writeArchive` would have
 * written and what the head of the package states. The files share their memory with the archive.
 */
export function readArchive(archive: Uint8Array, stated: ArchiveFacts, rules: ArchiveRules = {}): ArchiveRead {
  const refuse = (...found: Parameters<typeof issue>) => Object.freeze({ ok: false, issue: issue(...found) } as const);
  if (archive.length !== stated.bytes) return refuse('not_as_stated');
  const files: PackageFile[] = [];
  let before: Uint8Array | null = null;
  let at = 0;
  for (; at + end < archive.length; ) {
    if (files.length === stated.files) return refuse('not_as_stated');
    const entry = archive.subarray(at, at + block);
    const path = pathOf(entry);
    if (path === null) return refuse('path_form');
    if (entry[156] !== 0x30) return refuse(entry[156] === 0 ? 'archive_form' : 'not_a_file', path);
    const reason = pathReason(path);
    if (reason) return refuse(reason, path);

    const digits = String.fromCharCode(...entry.subarray(124, 135));
    const size = /^[0-7]{11}$/.test(digits) ? Number.parseInt(digits, 8) : 0;
    const name = encoder.encode(path);
    const order = before ? compare(before, name) : -1;
    if (order === 0) return refuse('path_twice', path);
    const start = at + block;
    const next = start + padded(size);
    if (order > 0 || next + end > archive.length || compare(entry, head(name, size)) !== 0 ||
        archive.subarray(start + size, next).some(Boolean)) return refuse('archive_form', path);
    files.push(Object.freeze({ path, bytes: archive.subarray(start, start + size) }));
    before = name;
    at = next;
  }
  if (at + end !== archive.length || archive.subarray(at).some(Boolean)) return refuse('archive_form');
  if (files.length !== stated.files) return refuse('not_as_stated');
  const [twice] = conflicts(files.map(file => file.path));
  if (twice !== undefined) return refuse('path_twice', files[twice]!.path);
  const foreign = rules.code ? files.find(file => !isCode(file.bytes)) : undefined;
  if (foreign) return refuse('not_ascii', foreign.path);
  return Object.freeze({ ok: true, files: Object.freeze(files) });
}
