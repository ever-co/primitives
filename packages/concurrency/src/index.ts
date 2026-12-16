// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

export const VERSION_PROPERTY = 'version';
export const IF_MATCH_HEADER = 'if-match';
export const VERSIONED_METADATA_KEY = 'VERSIONED_METADATA';
export const VERSION_EXPECTATION_PROPERTY = 'versionExpectation';

export type VersionParseFailure = 'malformed';
export interface IVersionExpectation {
  wildcard: boolean;
  versions: number[];
  target?: string;
}

export type IfMatchParse =
  | { status: 'match'; expectation: IVersionExpectation }
  | { status: 'invalid'; reason: VersionParseFailure };

export type VersionPrecondition =
  | { action: 'SKIP' }
  | { action: 'REQUIRE' }
  | { action: 'INVALID'; reason: VersionParseFailure }
  | { action: 'NOT_FOUND' }
  | { action: 'PROCEED'; expected: number; wildcard: boolean; versions: number[] }
  | { action: 'CONFLICT'; expectedVersion: number; actualVersion: number };

export type VersionedWriteOutcome =
  | { status: 'written'; version: number }
  | { status: 'conflict'; expectedVersion: number; actualVersion?: number }
  | { status: 'missing' };

export function isReadOnlyMethod(method?: string): boolean {
  return typeof method === 'string' && ['GET', 'HEAD', 'OPTIONS'].includes(method.toUpperCase());
}

function valid(value: unknown): value is number {
  return typeof value === 'number' && Number.isSafeInteger(value) && value > 0;
}

function digits(text: string): number | null {
  if (!/^[0-9]+$/.test(text)) return null;
  const n = Number(text);
  return valid(n) ? n : null;
}

export function parseEntityVersion(value: unknown): number | null {
  if (typeof value === 'string') return digits(value.trim());
  return valid(value) ? value : null;
}

/** Support numeric tags and the weak tag spelling used by existing clients. */
export function parseEntityTag(value: unknown): number | null {
  if (typeof value !== 'string') return valid(value) ? value : null;
  const tag = value.trim().replace(/^W\//i, '').trim();
  return digits(tag.startsWith('"') && tag.endsWith('"') ? tag.slice(1, -1) : tag);
}

export function formatEntityTag(version: number): string {
  if (!valid(version)) throw new DomainError('VERSION_INVALID', 'Expected a positive safe integer.');
  return '"' + version + '"';
}

export function bumpVersion(current?: number | null): number {
  if (typeof current === 'number' && current >= Number.MAX_SAFE_INTEGER) {
    throw new DomainError('VERSION_EXHAUSTED', 'The next version is outside the safe integer range.');
  }
  return valid(current) ? current + 1 : 1;
}

export function parseIfMatch(header: unknown): IfMatchParse | null {
  const value: unknown = Array.isArray(header) ? header[0] : header;
  if (value === undefined || value === null) return null;
  if (typeof value !== 'string') return { status: 'invalid', reason: 'malformed' };
  const raw = value.trim();
  if (!raw) return null;
  if (raw === '*') return { status: 'match', expectation: { wildcard: true, versions: [] } };
  const versions = new Set<number>();
  for (const token of raw.split(',')) {
    const n = parseEntityTag(token);
    if (n === null) return { status: 'invalid', reason: 'malformed' };
    versions.add(n);
  }
  return { status: 'match', expectation: { wildcard: false, versions: [...versions] } };
}

const unreadable = Symbol('unreadable');

function member(input: unknown, key: string): unknown {
  if (input === null || typeof input !== 'object') return undefined;
  const field = Object.getOwnPropertyDescriptor(input, key);
  if (!field) return undefined;
  return 'value' in field ? field.value : unreadable;
}

/** Prefer the nested version. Never coerce an object or array into an accepted version. */
export function versionFromResolverArgs(args: unknown): string | undefined {
  const nested = member(args, 'input');
  if (nested === unreadable) return 'invalid';
  const version = member(nested, 'version') ?? member(args, 'version');
  if (version === null || version === undefined) return undefined;
  if (typeof version === 'string' || typeof version === 'number' || typeof version === 'boolean') return String(version);
  return 'invalid';
}

export function matchesExpectation(expectation: IVersionExpectation, actual?: number | null): boolean {
  return valid(actual) && (expectation.wildcard === true ? expectation.versions.length === 0 :
    expectation.wildcard === false && expectation.versions.includes(actual));
}

/** Preflight only. The update must still include the accepted version in its predicate. */
export function evaluateVersionPrecondition(input: {
  ifMatch?: unknown;
  write: boolean;
  required?: boolean;
  exists?: boolean;
  currentVersion?: number | null;
}): VersionPrecondition {
  if (input.write === false) return { action: 'SKIP' };
  const parsed = parseIfMatch(input.ifMatch);
  if (parsed === null) return input.required === false ? { action: 'SKIP' } : { action: 'REQUIRE' };
  if (parsed.status === 'invalid') return { action: 'INVALID', reason: parsed.reason };
  if (input.exists === false) return { action: 'NOT_FOUND' };
  const { wildcard, versions } = parsed.expectation;
  const actual = parseEntityVersion(input.currentVersion);
  if (actual === null) return { action: 'PROCEED', expected: versions[0] ?? 0, wildcard, versions };
  if (!matchesExpectation(parsed.expectation, actual)) {
    return { action: 'CONFLICT', expectedVersion: versions[0]!, actualVersion: actual };
  }
  return { action: 'PROCEED', expected: actual, wildcard, versions: wildcard ? [] : [actual] };
}

export function evaluateVersionedWrite(input: {
  affected: number;
  expected: number;
  actualVersion?: number | null;
  exists?: boolean;
}): VersionedWriteOutcome {
  if (input.affected > 0) return { status: 'written', version: bumpVersion(input.expected) };
  if (input.exists === false) return { status: 'missing' };
  const actual = parseEntityVersion(input.actualVersion);
  return { status: 'conflict', expectedVersion: input.expected, ...(actual === null ? {} : { actualVersion: actual }) };
}

/** Snapshot client intent before awaiting the row. A stale list must never acquire the observed version. */
export async function resolveExpectedVersion(
  expectation: IVersionExpectation,
  readCurrent: () => Promise<number | null>,
): Promise<number | null> {
  const { wildcard } = expectation;
  const versions = [...expectation.versions];
  if (typeof wildcard !== 'boolean' || (wildcard && versions.length)) return null;
  if (!wildcard) {
    if (!versions.length || !versions.every(valid)) return null;
    if (versions.length === 1) return versions[0]!;
  }
  const current = parseEntityVersion(await readCurrent());
  if (current === null || wildcard || versions.includes(current)) return current;
  return versions[0]!;
}
