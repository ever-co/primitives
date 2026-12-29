// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { API_QUERY_LIMITS, ApiQueryError } from './query-ast.js';

export interface ConnectionPageSelection {
  readonly first?: number | null;
  readonly after?: string | null;
  readonly last?: number | null;
  readonly before?: string | null;
  readonly limit?: number | null;
  readonly offset?: number | null;
}

export interface OffsetConnection<T> {
  readonly nodes: readonly T[];
  readonly edges: readonly { readonly node: T; readonly cursor: string }[];
  readonly totalCount: number;
  readonly pageInfo: {
    readonly hasNextPage: boolean;
    readonly hasPreviousPage: boolean;
    readonly startCursor: string | null;
    readonly endCursor: string | null;
  };
}

function position(n: number): number {
  if (!Number.isSafeInteger(n) || n < 0) {
    throw new ApiQueryError('VALIDATION_FAILED', 'Expected a nonnegative safe integer.');
  }
  return n;
}

/** A zero-based row index encoded as standard, padded Base64. */
export function encodeOffsetCursor(offset: number): string {
  return btoa(String(position(offset)));
}

function invalidCursor(): never {
  throw new ApiQueryError('PAGINATION_CURSOR_INVALID', 'Expected a canonical offset cursor.');
}

/** Reject alternate encodings, including leading zeroes, omitted padding and unused bits. */
export function readCursorOffset(cursor: unknown): number {
  // A safe integer has at most 16 decimal digits.
  if (typeof cursor !== 'string' || cursor.length === 0 || cursor.length > 24) invalidCursor();
  let text: string;
  try {
    text = atob(cursor);
  } catch {
    return invalidCursor();
  }
  const value = Number(text);
  if (!Number.isSafeInteger(value) || value < 0 || encodeOffsetCursor(value) !== cursor) invalidCursor();
  return value;
}

function integer(n: number): number {
  if (!Number.isFinite(n)) throw new ApiQueryError('VALIDATION_FAILED', 'Expected a finite page parameter.');
  return Math.trunc(n);
}

function deepestStart(width: number): number {
  return width * API_QUERY_LIMITS.maxPageNumber;
}

/** Resolve an exclusive cursor or an offset before fetching a slice in display order. */
export function resolveConnectionWindow(
  selection?: ConnectionPageSelection | null,
): { skip: number; take: number } {
  if (selection != null && (typeof selection !== 'object' || Array.isArray(selection))) {
    throw new ApiQueryError('VALIDATION_FAILED', 'Expected a page selection object.');
  }
  const { first, after, last, before, limit, offset } = selection ?? {};
  if ((first != null && last != null) || (after != null && before != null)) {
    throw new ApiQueryError('PAGINATION_DIRECTION_CONFLICT', 'Choose one size and one anchor.');
  }
  if (last != null && before == null) {
    throw new ApiQueryError('PAGINATION_ANCHOR_REQUIRED', 'A backward page needs a before cursor.');
  }
  const byCursor = first != null || last != null || before != null || after != null;
  if (byCursor && (limit != null || offset != null)) {
    throw new ApiQueryError('PAGINATION_STYLE_CONFLICT', 'Use cursor or offset parameters separately.');
  }

  const size = integer(first ?? last ?? limit ?? 0) || API_QUERY_LIMITS.defaultPageSize;
  const width = Math.min(API_QUERY_LIMITS.maxPageSize, Math.max(1, size));
  let skip = 0;
  let take = width;
  if (after != null) {
    skip = readCursorOffset(after) + 1;
  } else if (before != null) {
    const end = readCursorOffset(before);
    take = Math.min(width, end);
    skip = end - take;
  } else if (offset != null) {
    skip = Math.max(0, integer(offset));
  }
  if (skip > deepestStart(width)) {
    throw new ApiQueryError('QUERY_PAGE_LIMIT_EXCEEDED', 'The requested window starts beyond the page limit.');
  }
  return { skip, take };
}

/** Wrap an already sliced, authorized page. Supply the original width for short pages. */
export function connectionFromOffsetPage<T>(
  page?: { readonly items?: readonly T[]; readonly total?: number } | null,
  skip = 0,
  take?: number,
): OffsetConnection<T> {
  const start = position(skip);
  const items = page?.items ?? [];
  const totalCount = position(page?.total ?? items.length);
  const width = take == null || take === 0 ? items.length : position(take);
  const nodes = [...items];
  const edges = nodes.map((node, index) => ({ node, cursor: encodeOffsetCursor(start + index) }));
  const end = start + nodes.length;
  return {
    nodes,
    edges,
    totalCount,
    pageInfo: {
      hasNextPage: end < totalCount && (nodes.length === 0 || end <= deepestStart(width)),
      hasPreviousPage: start > 0,
      startCursor: edges[0]?.cursor ?? null,
      endCursor: edges.at(-1)?.cursor ?? null,
    },
  };
}
