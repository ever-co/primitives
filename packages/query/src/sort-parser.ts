// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD
import { API_QUERY_LIMITS, ApiQueryError, type SortKey } from './query-ast.js';
import type { ApiQuerySchema } from './query-schema.js';
import { findDynamicSortField } from './dynamic-query-fields.js';

/** Reads a sort key's wire spelling into a field and a direction. */
function parseSortToken(token: string): SortKey | undefined {
  const trimmed = token.trim();
  if (trimmed.length === 0) {
    return undefined;
  }
  if (/^[+-](?:$|[+-])/.test(trimmed)) throw new ApiQueryError('VALIDATION_FAILED', 'Expected a sort field.');
  if (trimmed.startsWith('-')) {
    return { field: trimmed.slice(1), direction: 'DESC' };
  }
  if (trimmed.startsWith('+')) {
    return { field: trimmed.slice(1), direction: 'ASC' };
  }
  return { field: trimmed, direction: 'ASC' };
}

/** How deep the sort value may nest before it is refused rather than walked. */
const MAX_SORT_NESTING = 4;

/** Normalises anything that can carry sort tokens into a list of them. */
function toSortTokens(raw: unknown, depth = 0): string[] {
  if (raw === undefined || raw === null || raw === '') {
    return [];
  }
  if (depth > MAX_SORT_NESTING) {
    throw new ApiQueryError('VALIDATION_FAILED', `The sort parameter is nested more than ${MAX_SORT_NESTING} levels deep.`, {
      limit: MAX_SORT_NESTING
    });
  }
  if (Array.isArray(raw)) {
    return raw.flatMap((entry) => toSortTokens(entry, depth + 1));
  }
  if (typeof raw === 'string') {
    return raw.split(',');
  }
  if (typeof raw === 'object') {
    const candidate = raw as { field?: unknown; direction?: unknown };
    if (typeof candidate.field === 'string') {
      const direction = candidate.direction ?? 'ASC';
      const field = candidate.field.trim();
      if (typeof direction !== 'string' || !['ASC', 'DESC'].includes(direction.toUpperCase()) ||
          !field || field.includes(',') || /^[+-]/.test(field)) {
        throw new ApiQueryError('VALIDATION_FAILED', 'Invalid structured sort key.');
      }
      return [(direction.toUpperCase() === 'DESC' ? '-' : '') + field];
    }
  }
  throw new ApiQueryError('VALIDATION_FAILED', 'Expected a sort key.');
}

function assertSortable(field: string, schema?: ApiQuerySchema): void {
  if (!schema?.sortable) {
    return;
  }
  if (!schema.sortable.includes(field)) {
    throw new ApiQueryError('QUERY_SORT_NOT_ALLOWED', `"${field}" is not a sortable field of "${schema.resource}".`, {
      field,
      allowed: [...schema.sortable]
    });
  }
}

function toAllowedSortKey(key: SortKey, schema?: ApiQuerySchema): SortKey {
  const isDeclared = schema?.sortable?.includes(key.field) === true;
  if (isDeclared) {
    return key;
  }
  const dynamic = findDynamicSortField(key.field, schema);
  if (dynamic) {
    return { ...key, dynamic: dynamic.ref };
  }
  assertSortable(key.field, schema);
  return key;
}

/** Refuses more keys than the protocol allows. */
function assertSortKeyCount(count: number): void {
  if (count > API_QUERY_LIMITS.sortKeys) {
    throw new ApiQueryError(
      'QUERY_SORT_NOT_ALLOWED',
      `The request sorts by ${count} fields; at most ${API_QUERY_LIMITS.sortKeys} are allowed.`,
      { limit: API_QUERY_LIMITS.sortKeys, actual: count }
    );
  }
}

export function parseSort(raw: unknown, schema?: ApiQuerySchema): SortKey[] {
  const keys: SortKey[] = [];
  if (raw && typeof raw === 'object' && !Array.isArray(raw)) {
    const candidate = raw as Record<string, unknown>;
    if (typeof candidate.field === 'string') {
      const tokens = toSortTokens(raw);
      for (const token of tokens) {
        const key = parseSortToken(token);
        if (key) {
          keys.push(key);
        }
      }
    } else {
      for (const key of Object.keys(candidate).sort((left, right) => Number(left) - Number(right))) {
        const value = candidate[key];
        if (!/^\d+$/.test(key) || typeof value !== 'string' || value.includes(',')) {
          throw new ApiQueryError('VALIDATION_FAILED', 'Expected indexed sort keys.');
        }
        const parsed = parseSortToken(value);
        if (parsed) {
          keys.push(parsed);
        }
      }
    }
  } else {
    for (const token of toSortTokens(raw)) {
      const key = parseSortToken(token);
      if (key) {
        keys.push(key);
      }
    }
  }
  assertSortKeyCount(keys.length);
  return keys.map((key) => toAllowedSortKey(key, schema));
}

export function parseSortFromLegacyOrder(order: unknown, schema?: ApiQuerySchema): SortKey[] {
  const keys: SortKey[] = [];
  const pushEntry = (field: string, direction: unknown): void => {
    const normalised = String(direction ?? 'ASC').trim().toUpperCase();
    const descending = normalised.startsWith('DESC') || normalised.startsWith('-');
    keys.push({ field, direction: descending ? 'DESC' : 'ASC' });
  };
  const walk = (value: unknown, depth = 0): void => {
    if (!value || typeof value !== 'object') {
      return;
    }
    if (Array.isArray(value)) {
      if (depth >= MAX_SORT_NESTING) throw new ApiQueryError('VALIDATION_FAILED', 'Order nesting exceeds the limit.');
      value.forEach(item => walk(item, depth + 1));
      return;
    }
    for (const [field, direction] of Object.entries(value as Record<string, unknown>)) {
      if (direction && typeof direction === 'object') {
        continue;
      }
      pushEntry(field, direction);
    }
  };
  walk(order);
  return keys
    .filter((key) => !schema?.sortable || schema.sortable.includes(key.field))
    .slice(0, API_QUERY_LIMITS.sortKeys);
}

export function resolveEffectiveSort(requested: readonly SortKey[], schema?: ApiQuerySchema): SortKey[] {
  if (requested.length > 0) {
    return [...requested];
  }
  const defaults = toSortTokens(schema?.defaultSort)
    .map(token => parseSortToken(token))
    .filter((key): key is SortKey => !!key);
  assertSortKeyCount(defaults.length);
  return defaults;
}
