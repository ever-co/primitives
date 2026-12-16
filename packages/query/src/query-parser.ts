// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD
import {
  API_QUERY_LIMITS,
  type ApiQuery,
  type ApiQueryContext,
  ApiQueryError,
  type PageRequest,
  type SortKey,
  resolveDefaultPageSize,
  resolveMaxPageSize
} from './query-ast.js';
import { parseFilter } from './filter-parser.js';
import { parseSort, resolveEffectiveSort } from './sort-parser.js';
import { parseExpand, parseFields } from './field-selection.js';
import { CursorCodec } from '@ever-co/pagination';
import { DomainError } from '@ever-co/errors';
import type { ApiQuerySchema } from './query-schema.js';

/** The raw wire values a request carries, before any of them have been interpreted. */
export interface ApiQueryParams {
  /** Filter conditions: the nested object the query-string parser produced, or a JSON string. */
  readonly filter?: unknown;
  /** Sort keys: `-createdAt,name`, a list of tokens, or a list of `{ field, direction }`. */
  readonly sort?: unknown;
  /** The page: `{ number, limit, after, before }`, in any of the shapes the wire allows. */
  readonly page?: unknown;
  /** Sparse fieldset: `id,title,lines.sku`, a list, or an object with truthy leaves. */
  readonly fields?: unknown;
  /** Relation expansion: `customer,lines.variant`, or a list. */
  readonly expand?: unknown;
  /** Free text over the resource's declared searchable fields. */
  readonly q?: unknown;
  /** Whether soft-deleted rows are included. */
  readonly withDeleted?: unknown;
  /** The public name, when the caller knows it independently of the schema. */
  readonly resource?: string;
  /** Request-scoped overrides, forwarded rather than interpreted. */
  readonly context?: ApiQueryContext;
  /** Whether the values came from the legacy single-JSON parameter. */
  readonly legacy?: boolean;
}

/** Reads a positive integer from a wire value. */
function toInteger(value: unknown): number | undefined {
  if (value === undefined || value === null || value === '') {
    return undefined;
  }
  const parsed = typeof value === 'string' && /^[+-]?\d+$/.test(value.trim()) ? Number(value) : value;
  return typeof parsed === 'number' && Number.isSafeInteger(parsed) ? parsed : undefined;
}

/** Reads the page object out of whatever the wire produced. */
function toPageObject(raw: unknown): Record<string, unknown> {
  if (raw === undefined || raw === null || raw === '') {
    return {};
  }
  if (typeof raw === 'string') {
    try {
      raw = JSON.parse(raw);
    } catch {
      throw new ApiQueryError('VALIDATION_FAILED', 'The page parameter is not valid JSON.');
    }
  }
  if (raw && typeof raw === 'object' && !Array.isArray(raw)) {
    return raw as Record<string, unknown>;
  }
  throw new ApiQueryError('VALIDATION_FAILED', 'The page parameter must be an object.');
}

export function parsePage(raw: unknown, schema?: ApiQuerySchema, sort?: readonly SortKey[]): PageRequest {
  const page = toPageObject(raw);
  const ceiling = resolveMaxPageSize(schema?.maxPageSize);
  const requestedLimit = toInteger(page.limit);
  if (page.limit !== undefined && page.limit !== null && page.limit !== '' && requestedLimit === undefined) {
    throw new ApiQueryError('VALIDATION_FAILED', 'The page limit must be a whole number.', { actual: page.limit });
  }
  if (requestedLimit !== undefined && requestedLimit > ceiling) {
    throw new ApiQueryError('QUERY_PAGE_LIMIT_EXCEEDED', `A page may hold at most ${ceiling} rows.`, {
      limit: ceiling,
      actual: requestedLimit
    });
  }
  if (requestedLimit !== undefined && requestedLimit <= 0) {
    throw new ApiQueryError('VALIDATION_FAILED', 'A page must hold at least one row.', { actual: requestedLimit });
  }
  const limit = requestedLimit ?? resolveDefaultPageSize(schema?.defaultPageSize, schema?.maxPageSize);
  for (const cursor of [page.after, page.before]) {
    if (cursor != null && typeof cursor !== 'string') {
      throw new ApiQueryError('QUERY_CURSOR_INVALID', 'A cursor must be a string.');
    }
  }
  const after = typeof page.after === 'string' && page.after.length > 0 ? page.after : undefined;
  const before = typeof page.before === 'string' && page.before.length > 0 ? page.before : undefined;
  const number = toInteger(page.number);
  if (page.number !== undefined && page.number !== null && page.number !== '' && number === undefined) {
    throw new ApiQueryError('VALIDATION_FAILED', 'The page number must be a whole number.', { actual: page.number });
  }
  if (after && before) {
    throw new ApiQueryError('QUERY_PAGE_LIMIT_EXCEEDED', 'Only one cursor direction may be used.');
  }
  if ((after || before) && number !== undefined) {
    throw new ApiQueryError('QUERY_PAGE_LIMIT_EXCEEDED', 'A cursor and a page number cannot be combined.', {
      cursor: after ? 'after' : 'before',
      number
    });
  }
  if (after || before) {
    if (!schema?.defaultSort || schema.defaultSort.length === 0) {
      throw new ApiQueryError(
        'QUERY_CURSOR_INVALID',
        `"${schema?.resource ?? 'This resource'}" declares no default sort and cannot be cursor-paginated.`
      );
    }
    const effectiveSort = sort ?? resolveEffectiveSort([], schema);
    try {
      CursorCodec.decodeForSort(after ?? before, effectiveSort);
    } catch (error) {
      if (!(error instanceof DomainError) ||
          (error.code !== 'QUERY_CURSOR_INVALID' && error.code !== 'QUERY_CURSOR_SORT_MISMATCH')) throw error;
      throw new ApiQueryError(error.code, error.message);
    }
    return { mode: 'CURSOR', limit, after, before };
  }
  const resolvedNumber = number ?? 1;
  if (resolvedNumber <= 0) {
    throw new ApiQueryError('VALIDATION_FAILED', 'Page numbers are one-based.', { actual: resolvedNumber });
  }
  if (resolvedNumber > API_QUERY_LIMITS.maxPageNumber) {
    throw new ApiQueryError(
      'QUERY_PAGE_LIMIT_EXCEEDED',
      `Page ${resolvedNumber} is beyond page ${API_QUERY_LIMITS.maxPageNumber}, which is the deepest an offset query may read.`,
      { limit: API_QUERY_LIMITS.maxPageNumber, actual: resolvedNumber }
    );
  }
  return { mode: 'OFFSET', number: resolvedNumber, limit };
}

export function parseSearch(raw: unknown): string | undefined {
  if (raw === undefined || raw === null) {
    return undefined;
  }
  if (typeof raw !== 'string') throw new ApiQueryError('VALIDATION_FAILED', 'Expected text.');
  const text = raw.trim();
  if (text.length === 0) {
    return undefined;
  }
  if (text.length > API_QUERY_LIMITS.searchLength) {
    throw new ApiQueryError('VALIDATION_FAILED', `The search text may be at most ${API_QUERY_LIMITS.searchLength} characters.`, {
      limit: API_QUERY_LIMITS.searchLength,
      actual: text.length
    });
  }
  return text;
}

/** Reads a boolean the way the platform's existing query transforms read one. */
function toBoolean(value: unknown): boolean {
  if (typeof value === 'boolean') {
    return value;
  }
  if (value === undefined || value === null || value === '') {
    return false;
  }
  return typeof value === 'string' && value.trim().toLowerCase() === 'true';
}

export function toApiQuery(params: ApiQueryParams, schema?: ApiQuerySchema): ApiQuery {
  if (schema && params.resource !== undefined && params.resource !== schema.resource) {
    throw new ApiQueryError('VALIDATION_FAILED', 'The requested resource and schema must agree.');
  }
  const requestedSort = parseSort(params.sort, schema);
  const sort = resolveEffectiveSort(requestedSort, schema);
  return {
    resource: params.resource ?? schema?.resource ?? 'unknown',
    filter: parseFilter(params.filter, schema),
    sort,
    page: parsePage(params.page, schema, sort),
    fields: parseFields(params.fields, schema),
    expand: parseExpand(params.expand, schema),
    q: parseSearch(params.q),
    withDeleted: toBoolean(params.withDeleted),
    context: params.context ?? {},
    legacy: params.legacy === true
  };
}

export function toSkip(query: ApiQuery): number {
  if (query.page.mode !== 'OFFSET') {
    return 0;
  }
  return (query.page.number - 1) * query.page.limit;
}

export function pageNumberFromOffset(offset: unknown, limit: number): number {
  const resolved = toInteger(offset);
  if (resolved === undefined && offset != null && offset !== '') {
    throw new ApiQueryError('VALIDATION_FAILED', 'Expected a whole offset.');
  }
  if (resolved === undefined || resolved <= 0) {
    return 1;
  }
  const size = Number.isSafeInteger(limit) && limit > 0 ? limit : resolveDefaultPageSize();
  const number = Math.floor(resolved / size) + 1;
  if (number > API_QUERY_LIMITS.maxPageNumber) {
    throw new ApiQueryError(
      'QUERY_PAGE_LIMIT_EXCEEDED',
      `An offset of ${resolved} is beyond the deepest offset an offset query may read.`,
      { limit: API_QUERY_LIMITS.maxPageNumber * size, actual: resolved }
    );
  }
  return number;
}
