// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD
import { API_QUERY_LIMITS, ApiQueryError, type FieldSelection } from './query-ast.js';
import type { ApiQuerySchema } from './query-schema.js';

/** Reads a comma-separated path list, or a list already split. */
function toPathList(raw: unknown, depth = 0): string[] {
  if (raw === undefined || raw === null || raw === '') {
    return [];
  }
  if (Array.isArray(raw)) {
    if (depth >= 4) throw new ApiQueryError('VALIDATION_FAILED', 'Path list nesting exceeds the limit.');
    return raw.flatMap((entry) => toPathList(entry, depth + 1));
  }
  if (typeof raw === 'string') {
    return raw
      .split(',')
      .map((entry) => entry.trim())
      .filter((entry) => entry.length > 0);
  }
  throw new ApiQueryError('VALIDATION_FAILED', 'Expected a path or a list of paths.');
}

/** Splits a dotted path and checks it against the segment cap. */
function splitPath(path: string, limit: number, code: 'QUERY_FIELD_NOT_SELECTABLE' | 'QUERY_EXPAND_DEPTH_EXCEEDED'): string[] {
  const segments = path.split('.');
  if (segments.some(segment => !segment)) {
    throw new ApiQueryError('VALIDATION_FAILED', 'A field path must name something.');
  }
  if (segments.length > limit) {
    throw new ApiQueryError(code, `"${path}" has ${segments.length} segments; at most ${limit} are allowed.`, {
      path,
      limit,
      actual: segments.length
    });
  }
  return segments;
}

/** Checks every path against an allow-list, naming the list it was measured against. */
function assertAllowed(paths: readonly string[], allowed: readonly string[] | undefined, resource: string, code: 'QUERY_FIELD_NOT_SELECTABLE' | 'QUERY_EXPAND_NOT_ALLOWED'): void {
  if (!allowed) {
    return;
  }
  for (const path of paths) {
    if (!allowed.includes(path)) {
      throw new ApiQueryError(code, `"${path}" is not available on "${resource}".`, { path, allowed: [...allowed] });
    }
  }
}

export function parseFields(raw: unknown, schema?: ApiQuerySchema): FieldSelection | undefined {
  const paths = raw && typeof raw === 'object' && !Array.isArray(raw) ? flattenSelectObject(raw) : toPathList(raw);
  if (paths.length === 0) {
    return undefined;
  }
  if (paths.length > API_QUERY_LIMITS.fieldPaths) {
    throw new ApiQueryError(
      'QUERY_FIELD_NOT_SELECTABLE',
      `The request selects ${paths.length} paths; at most ${API_QUERY_LIMITS.fieldPaths} are allowed.`,
      { limit: API_QUERY_LIMITS.fieldPaths, actual: paths.length }
    );
  }
  for (const path of paths) {
    splitPath(path, API_QUERY_LIMITS.fieldPathSegments, 'QUERY_FIELD_NOT_SELECTABLE');
  }
  assertAllowed(paths, schema?.selectable, schema?.resource ?? 'this resource', 'QUERY_FIELD_NOT_SELECTABLE');
  return { paths: Array.from(new Set(paths)) };
}

export function flattenSelectObject(value: unknown): string[] {
  const paths: string[] = [];
  const walk = (node: unknown, prefix: string): void => {
    if (!node || typeof node !== 'object') {
      if (prefix && node) {
        paths.push(prefix);
      }
      return;
    }
    for (const [key, child] of Object.entries(node as Record<string, unknown>)) {
      if (!key) throw new ApiQueryError('VALIDATION_FAILED', 'An empty field name is invalid.');
      const path = prefix ? `${prefix}.${key}` : key;
      if (child && typeof child === 'object' && !Array.isArray(child)) {
        splitPath(path, API_QUERY_LIMITS.fieldPathSegments, 'QUERY_FIELD_NOT_SELECTABLE');
        walk(child, path);
        continue;
      }
      if (child) {
        paths.push(path);
      }
    }
  };
  walk(value, '');
  return paths;
}

export function parseExpand(raw: unknown, schema?: ApiQuerySchema): string[] {
  const paths = toPathList(raw);
  if (paths.length === 0) {
    return [];
  }
  if (paths.length > API_QUERY_LIMITS.expandPaths) {
    throw new ApiQueryError(
      'QUERY_EXPAND_DEPTH_EXCEEDED',
      `The request expands ${paths.length} relations; at most ${API_QUERY_LIMITS.expandPaths} are allowed.`,
      { limit: API_QUERY_LIMITS.expandPaths, actual: paths.length }
    );
  }
  for (const path of paths) {
    splitPath(path, API_QUERY_LIMITS.expandDepth, 'QUERY_EXPAND_DEPTH_EXCEEDED');
  }
  assertAllowed(paths, schema?.expandable, schema?.resource ?? 'this resource', 'QUERY_EXPAND_NOT_ALLOWED');
  return Array.from(new Set(paths));
}

interface Projection {
  whole: boolean;
  children: Map<string, Projection>;
}

function project(value: unknown, tree: Projection): unknown {
  if (tree.whole || value === null) return value;
  if (Array.isArray(value)) {
    return value.map(item => Array.isArray(item) ? null : project(item, tree) ?? null);
  }
  if (typeof value !== 'object') return undefined;
  const output: Record<string, unknown> = {};
  for (const [key, branch] of tree.children) {
    if (!Object.hasOwn(value, key)) continue;
    const child = project((value as Record<string, unknown>)[key], branch);
    if (child !== undefined) output[key] = child;
  }
  return output;
}

/** Project own properties of authorized records and their to-many relations. */
export function applyProjection(
  rows: readonly Record<string, unknown>[], selection?: FieldSelection
): readonly Record<string, unknown>[] {
  if (!selection?.paths.length) return rows;
  const tree: Projection = { whole: false, children: new Map() };
  for (const path of selection.paths) {
    const parts = path.split('.');
    if (parts.some(key => !key || key === '__proto__')) continue;
    if (parts.length > 32) throw new ApiQueryError('QUERY_FIELD_NOT_SELECTABLE', 'Projection is too deep.');
    let node = tree;
    for (const part of parts) {
      let next = node.children.get(part);
      if (!next) {
        next = { whole: false, children: new Map() };
        node.children.set(part, next);
      }
      node = next;
    }
    node.whole = true;
  }
  return rows.map(row => project(row, tree) as Record<string, unknown>);
}
