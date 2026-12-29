// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD
import { DomainError, type ErrorDetail } from '@ever-co/errors';

/** Every operator the query protocol understands. */
export type FilterOperator =
  | 'eq'
  | 'ne'
  | 'in'
  | 'nin'
  | 'like'
  | 'ilike'
  | 'gt'
  | 'gte'
  | 'lt'
  | 'lte'
  | 'between'
  | 'isNull'
  | 'contains';

export interface DynamicQueryFieldRef {
  readonly prefix: string;
  readonly key: string;
  /** The public name of the resource the field was resolved on. */
  readonly resource: string;
}

export type FilterNode =
  | {
      readonly kind: 'condition';
      /** The path from the resource root, one or two segments. */
      readonly path: readonly string[];
      readonly op: FilterOperator;
      /** The value, already coerced to the field's kind. Never a bare `null` — see `isNull`. */
      readonly value: unknown;
      /** Set when the path names a dynamic field: the translator hands the condition to its resolver. */
      readonly dynamic?: DynamicQueryFieldRef;
    }
  | { readonly kind: 'and'; readonly children: readonly FilterNode[]; readonly negated?: boolean }
  | { readonly kind: 'or'; readonly children: readonly FilterNode[]; readonly negated?: boolean };

/** One sort key: a field the resource allows sorting by, and the direction. */
export interface SortKey {
  readonly field: string;
  readonly direction: 'ASC' | 'DESC';
  /** Set when the field is a dynamic field: the translator hands the key to its resolver. */
  readonly dynamic?: DynamicQueryFieldRef;
}

export type PageRequest =
  | { readonly mode: 'OFFSET'; readonly number: number; readonly limit: number }
  | { readonly mode: 'CURSOR'; readonly limit: number; readonly after?: string | undefined; readonly before?: string | undefined };

/** A sparse fieldset: the paths a caller asked for, in the order they asked for them. */
export interface FieldSelection {
  readonly paths: readonly string[];
}

/** The request-scoped overrides the protocol forwards without interpreting. */
export interface ApiQueryContext {
  readonly locale?: string;
  readonly currency?: string;
  readonly channelId?: string;
  readonly regionId?: string;
}

/** Everything a list route needs, in one object, after validation and normalisation. */
export interface ApiQuery {
  /** The public name: `role`, never a storage-qualified name. */
  readonly resource: string;
  readonly filter?: FilterNode | undefined;
  readonly sort: readonly SortKey[];
  readonly page: PageRequest;
  readonly fields?: FieldSelection | undefined;
  readonly expand: readonly string[];
  readonly q?: string | undefined;
  readonly withDeleted: boolean;
  readonly context: ApiQueryContext;
  /** True when the caller used the legacy single-JSON parameter, so the response can say so. */
  readonly legacy: boolean;
}

export const API_QUERY_LIMITS = {
  /** Segments in a filter path: `customer.name` is two, `customer.address.city` is not allowed. */
  filterPathSegments: 2,
  /** How deep boolean groups may nest. */
  filterNestingLevels: 2,
  /** Elements in one boolean group. */
  filterGroupSize: 20,
  /** Keys in one filter object: the top level, and every boolean-group member. */
  filterTopLevelKeys: 32,
  /** Values in one `in` / `nin` list. */
  inListWidth: 200,
  filterDisjunctions: 256,
  /** Sort keys in one request. */
  sortKeys: 3,
  /** Paths in one `fields` selection. */
  fieldPaths: 60,
  /** Segments in one `fields` path. */
  fieldPathSegments: 2,
  /** Paths in one `expand` list. */
  expandPaths: 5,
  /** Segments in one `expand` path. */
  expandDepth: 3,
  /** Characters in the free-text parameter. */
  searchLength: 128,
  /** Bytes of the whole query string. */
  queryStringBytes: 8192,
  /** The highest one-based page number an offset page may ask for. */
  maxPageNumber: 1000,
  /** Page size when the caller does not ask for one. */
  defaultPageSize: 20,
  legacyDefaultPageSize: 10,
  /** The largest page size any resource may be read with. */
  maxPageSize: 100,
  /** Characters in one opaque cursor. A cursor is minted by this server and is never long. */
  cursorLength: 512
} as const;

export type ApiQueryErrorCode =
  | 'PAGINATION_DIRECTION_CONFLICT'
  | 'PAGINATION_ANCHOR_REQUIRED'
  | 'PAGINATION_STYLE_CONFLICT'
  | 'PAGINATION_CURSOR_INVALID'
  | 'VALIDATION_FAILED'
  | 'VALIDATION_INVALID_ENUM'
  | 'VALIDATION_INVALID_DATE_RANGE'
  | 'VALIDATION_MONEY_PRECISION'
  | 'VALIDATION_URI_TOO_LONG'
  | 'QUERY_UNKNOWN_FILTER_FIELD'
  | 'QUERY_UNSUPPORTED_OPERATOR'
  | 'QUERY_FILTER_DEPTH_EXCEEDED'
  | 'QUERY_NESTING_LIMIT_EXCEEDED'
  | 'QUERY_SORT_NOT_ALLOWED'
  | 'QUERY_FIELD_NOT_SELECTABLE'
  | 'QUERY_EXPAND_NOT_ALLOWED'
  | 'QUERY_EXPAND_DEPTH_EXCEEDED'
  | 'QUERY_PAGE_LIMIT_EXCEEDED'
  | 'QUERY_CURSOR_INVALID'
  | 'QUERY_CURSOR_SORT_MISMATCH';

export class ApiQueryError extends DomainError<ApiQueryErrorCode> {
  readonly allowed: readonly string[] | undefined;
  constructor(code: ApiQueryErrorCode, message: string, context: Readonly<Record<string, unknown>> = {}) {
    const details: Record<string, ErrorDetail> = Object.create(null);
    for (const [key, value] of Object.entries(context)) {
      if (value === null || typeof value === 'string' || typeof value === 'boolean' ||
          (typeof value === 'number' && Number.isFinite(value))) {
        details[key] = value;
      }
    }
    super(code, message, details);
    this.name = 'ApiQueryError';
    const allowed = context.allowed;
    this.allowed = Array.isArray(allowed) && allowed.every(key => typeof key === 'string')
      ? Object.freeze([...allowed]) : undefined;
  }
}

export function isApiQueryError(value: unknown): value is ApiQueryError {
  return value instanceof ApiQueryError;
}

export function validateQueryStringLength(rawQueryString?: string | null): void {
  if (!rawQueryString) {
    return;
  }
  const bytes = new TextEncoder().encode(rawQueryString).length;
  if (bytes > API_QUERY_LIMITS.queryStringBytes) {
    throw new ApiQueryError('VALIDATION_URI_TOO_LONG', `The query string is ${bytes} bytes; the maximum is ${API_QUERY_LIMITS.queryStringBytes}.`, {
      limit: API_QUERY_LIMITS.queryStringBytes,
      actual: bytes
    });
  }
}

export function formatSortKeys(sort: readonly SortKey[] | undefined): string {
  if (!sort || sort.length === 0) {
    return '';
  }
  return sort.map((key) => (key.direction === 'DESC' ? `-${key.field}` : key.field)).join(',');
}

export function resolveDefaultPageSize(defaultPageSize?: number, maxPageSize?: number): number {
  const ceiling = resolveMaxPageSize(maxPageSize);
  const requested = Number.isFinite(defaultPageSize) && (defaultPageSize as number) > 0 ? (defaultPageSize as number) : API_QUERY_LIMITS.defaultPageSize;
  return Math.max(1, Math.min(Math.floor(requested), ceiling));
}

export function resolveMaxPageSize(maxPageSize?: number): number {
  if (!Number.isFinite(maxPageSize) || (maxPageSize as number) <= 0) {
    return API_QUERY_LIMITS.maxPageSize;
  }
  return Math.max(1, Math.min(Math.floor(maxPageSize as number), API_QUERY_LIMITS.maxPageSize));
}
