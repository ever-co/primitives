// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD
import {
  API_QUERY_LIMITS,
  ApiQueryError,
  type DynamicQueryFieldRef,
  type FilterNode,
  type FilterOperator
} from './query-ast.js';
import type { ApiQueryFieldKind, ApiQuerySchema } from './query-schema.js';
import { findDynamicFilterField } from './dynamic-query-fields.js';

export const FILTER_OPERATORS_BY_KIND: Readonly<Record<ApiQueryFieldKind, readonly FilterOperator[]>> = {
  ID: ['eq', 'ne', 'in', 'nin', 'isNull'],
  STRING: ['eq', 'ne', 'in', 'nin', 'like', 'ilike', 'isNull', 'contains'],
  NUMBER: ['eq', 'ne', 'in', 'nin', 'gt', 'gte', 'lt', 'lte', 'between', 'isNull'],
  DECIMAL: ['eq', 'ne', 'in', 'nin', 'gt', 'gte', 'lt', 'lte', 'between', 'isNull'],
  DATE: ['eq', 'ne', 'in', 'nin', 'gt', 'gte', 'lt', 'lte', 'between', 'isNull'],
  BOOLEAN: ['eq', 'ne', 'in', 'nin', 'isNull'],
  ENUM: ['eq', 'ne', 'in', 'nin', 'isNull'],
  JSON: ['eq', 'ne', 'isNull', 'contains']
};

export const DEFAULT_FILTER_OPERATORS: readonly FilterOperator[] = ['eq', 'ne', 'in', 'nin', 'isNull'];

/** Every operator name, for the "unknown operator" message. */
const ALL_FILTER_OPERATORS: readonly FilterOperator[] = [
  'eq',
  'ne',
  'in',
  'nin',
  'like',
  'ilike',
  'gt',
  'gte',
  'lt',
  'lte',
  'between',
  'isNull',
  'contains'
];

/** The boolean group keys a filter object may carry. */
const GROUP_KEYS = ['$and', '$or'] as const;
type GroupKey = (typeof GROUP_KEYS)[number];

/** A value that is a plain object rather than an array or a scalar. */
function isPlainObject(value: unknown): value is Record<string, unknown> {
  return !!value && typeof value === 'object' && !Array.isArray(value) && !(value instanceof Date);
}

/** The operators a field accepts, given its declared kind. */
export function operatorsForKind(kind: ApiQueryFieldKind | undefined): readonly FilterOperator[] {
  if (!kind) {
    return DEFAULT_FILTER_OPERATORS;
  }
  return Object.hasOwn(FILTER_OPERATORS_BY_KIND, kind) ? FILTER_OPERATORS_BY_KIND[kind] : DEFAULT_FILTER_OPERATORS;
}

/** Splits a path into its segments, refusing anything the grammar does not allow. */
function parsePath(rawPath: string): readonly string[] {
  const segments = rawPath.split('.');
  if (segments.some(part => !part)) {
    throw new ApiQueryError('VALIDATION_FAILED', 'A filter key must name a field.');
  }
  if (segments.length > API_QUERY_LIMITS.filterPathSegments) {
    throw new ApiQueryError(
      'QUERY_FILTER_DEPTH_EXCEEDED',
      `The filter path "${rawPath}" has ${segments.length} segments; at most ${API_QUERY_LIMITS.filterPathSegments} are allowed.`,
      { path: rawPath, limit: API_QUERY_LIMITS.filterPathSegments, actual: segments.length }
    );
  }
  return segments;
}

function assertFilterable(path: string, schema?: ApiQuerySchema): ApiQueryFieldKind | undefined {
  const kind = schema?.kinds && Object.hasOwn(schema.kinds, path) ? schema.kinds[path] : undefined;
  if (!schema?.filterable) {
    return kind;
  }
  if (!schema.filterable.includes(path)) {
    throw new ApiQueryError('QUERY_UNKNOWN_FILTER_FIELD', `"${path}" is not a filterable field of "${schema.resource}".`, {
      field: path,
      allowed: [...schema.filterable]
    });
  }
  return kind;
}

/** A filter field: its kind, and the dynamic field it names when it is one. */
interface FilterField {
  readonly kind: ApiQueryFieldKind | undefined;
  readonly dynamic?: DynamicQueryFieldRef;
}

function resolveFilterField(path: string, schema?: ApiQuerySchema): FilterField {
  const isDeclared = schema?.filterable?.includes(path) === true;
  if (isDeclared) {
    return { kind: assertFilterable(path, schema) };
  }
  const dynamic = findDynamicFilterField(path, schema);
  if (dynamic) {
    return { kind: dynamic.field.kind, dynamic: dynamic.ref };
  }
  return { kind: assertFilterable(path, schema) };
}

/** One condition node; a dynamic field's condition carries the field, for the translator to hand to its resolver. */
function conditionNode(
  path: readonly string[],
  op: FilterOperator,
  value: unknown,
  dynamic: DynamicQueryFieldRef | undefined
): FilterNode {
  if (!dynamic) {
    return { kind: 'condition', path, op, value };
  }
  return { kind: 'condition', path, op, value, dynamic };
}

/** Checks the operator against the field's kind. */
function assertOperatorAllowed(op: string, path: string, kind: ApiQueryFieldKind | undefined): FilterOperator {
  if (!ALL_FILTER_OPERATORS.includes(op as FilterOperator)) {
    throw new ApiQueryError('QUERY_UNSUPPORTED_OPERATOR', `"${op}" is not an operator of the query protocol.`, {
      field: path,
      operator: op,
      allowed: [...ALL_FILTER_OPERATORS]
    });
  }
  const operator = op as FilterOperator;
  const allowed = operatorsForKind(kind);
  if (!allowed.includes(operator)) {
    throw new ApiQueryError(
      'QUERY_UNSUPPORTED_OPERATOR',
      `The operator "${operator}" is not supported for "${path}"${kind ? ` (${kind})` : ''}.`,
      { field: path, operator, kind: kind ?? null, allowed: [...allowed] }
    );
  }
  return operator;
}

/** A decimal string: an optionally signed integer part and an optional fraction. */
const DECIMAL_PATTERN = /^-?\d+(\.\d+)?$/;

/** An ISO-8601 instant carrying an offset or a `Z`, which is what a date filter must be. */
// Date-only bounds are UTC midnight. Timestamps must identify a unique instant.
const ISO_INSTANT_PATTERN = /^(\d{4}-\d{2}-\d{2})(?:T(?:[01]\d|2[0-3]):[0-5]\d(?::[0-5]\d(?:\.\d{1,3})?)?(?:Z|[+-](?:[01]\d|2[0-3]):[0-5]\d))?$/;

function isRealCalendarDate(text: string): boolean {
  const match = ISO_INSTANT_PATTERN.exec(text);
  if (!match) return false;
  const day = new Date(match[1]!);
  return Number.isFinite(day.getTime()) && day.toISOString().slice(0, 10) === match[1];
}

function toList(value: unknown, path: string, op: FilterOperator): unknown[] {
  let values: unknown[];
  if (Array.isArray(value)) {
    values = value.filter((entry) => entry !== undefined);
  } else if (typeof value === 'string') {
    values = value
      .split(',')
      .map((entry) => entry.trim())
      .filter((entry) => entry.length > 0);
  } else {
    values = [value];
  }
  if (values.length === 0) {
    throw new ApiQueryError('VALIDATION_INVALID_ENUM', `The "${op}" filter for "${path}" has no values.`, { field: path });
  }
  if (values.length > API_QUERY_LIMITS.inListWidth) {
    throw new ApiQueryError(
      'QUERY_FILTER_DEPTH_EXCEEDED',
      `The "${op}" filter for "${path}" has ${values.length} values; at most ${API_QUERY_LIMITS.inListWidth} are allowed.`,
      { field: path, limit: API_QUERY_LIMITS.inListWidth, actual: values.length }
    );
  }
  return values;
}

/** Coerces one value to the field's kind, refusing anything that would silently change meaning. */
function coerceValue(value: unknown, kind: ApiQueryFieldKind | undefined, path: string, op: FilterOperator): unknown {
  if (op === 'isNull') {
    if (typeof value !== 'boolean' && typeof value !== 'string') {
      throw new ApiQueryError('VALIDATION_FAILED', 'Expected a boolean null test.');
    }
    const flag = typeof value === 'boolean' ? value : String(value).toLowerCase() === 'true';
    if (typeof value !== 'boolean' && !['true', 'false'].includes(String(value).toLowerCase())) {
      throw new ApiQueryError('VALIDATION_FAILED', `The "isNull" filter for "${path}" takes true or false.`, { field: path });
    }
    return flag;
  }
  if (op === 'in' || op === 'nin') {
    return toList(value, path, op).map((entry) => coerceScalar(entry, kind, path, op));
  }
  if (op === 'between') {
    const bounds = toList(value, path, op);
    if (bounds.length !== 2) {
      throw new ApiQueryError(kind === 'DATE' ? 'VALIDATION_INVALID_DATE_RANGE' : 'VALIDATION_FAILED', `The "between" filter for "${path}" takes exactly two values.`, {
        field: path,
        actual: bounds.length
      });
    }
    const coerced = bounds.map((entry) => coerceScalar(entry, kind, path, op));
    if (kind === 'DATE' && Date.parse(String(coerced[0])) > Date.parse(String(coerced[1]))) {
      throw new ApiQueryError('VALIDATION_INVALID_DATE_RANGE', `The "between" filter for "${path}" is reversed.`, {
        field: path,
        from: coerced[0],
        to: coerced[1]
      });
    }
    return coerced;
  }
  if (op === 'contains' && kind === 'JSON') {
    return value;
  }
  return coerceScalar(value, kind, path, op);
}

/** Coerces a scalar to the field's kind. */
function coerceScalar(value: unknown, kind: ApiQueryFieldKind | undefined, path: string, op: FilterOperator): unknown {
  if (kind !== 'JSON' && value != null && typeof value === 'object') {
    throw new ApiQueryError('VALIDATION_FAILED', 'Expected a scalar filter value.', { field: path });
  }
  if (value === null || value === undefined) {
    throw new ApiQueryError('VALIDATION_FAILED', `The "${op}" filter for "${path}" needs a value; use "isNull" to test for one.`, {
      field: path,
      operator: op
    });
  }
  switch (kind) {
    case 'NUMBER': {
      const parsed = typeof value === 'number' ? value : Number(String(value).trim());
      if (!Number.isFinite(parsed) || (typeof value === 'string' && !/^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/.test(value.trim()))) {
        throw new ApiQueryError('VALIDATION_FAILED', `The "${op}" filter for "${path}" needs a number.`, { field: path });
      }
      return parsed;
    }
    case 'DECIMAL': {
      if (typeof value === 'number' && !Number.isSafeInteger(value)) {
        throw new ApiQueryError('VALIDATION_MONEY_PRECISION', `The "${op}" filter for "${path}" needs a decimal string, not a fractional number.`, {
          field: path,
          value
        });
      }
      const text = String(value).trim();
      if (!DECIMAL_PATTERN.test(text)) {
        throw new ApiQueryError('VALIDATION_MONEY_PRECISION', `The "${op}" filter for "${path}" needs a decimal string.`, {
          field: path,
          value
        });
      }
      return text;
    }
    case 'BOOLEAN': {
      if (typeof value === 'boolean') {
        return value;
      }
      const text = String(value).trim().toLowerCase();
      if (text !== 'true' && text !== 'false') {
        throw new ApiQueryError('VALIDATION_FAILED', `The "${op}" filter for "${path}" needs true or false.`, { field: path });
      }
      return text === 'true';
    }
    case 'DATE': {
      const text = String(value).trim();
      if (!isRealCalendarDate(text) || Number.isNaN(Date.parse(text))) {
        throw new ApiQueryError('VALIDATION_INVALID_DATE_RANGE', `The "${op}" filter for "${path}" needs an ISO-8601 date.`, {
          field: path,
          value
        });
      }
      return text;
    }
    case 'JSON':
      return value;
    case 'ID':
    case 'STRING':
    case 'ENUM':
      return typeof value === 'string' ? value : String(value);
    default:
      return value;
  }
}

/** Parses one `{ op: value }` object — or a bare scalar, which is shorthand for `eq`. */
function parseConditionObject(
  segments: readonly string[],
  path: string,
  value: unknown,
  field: FilterField
): FilterNode[] {
  const normalisedPath = path;
  const { kind, dynamic } = field;
  if (!isPlainObject(value)) {
    const op: FilterOperator = Array.isArray(value) ? 'in' : 'eq';
    assertOperatorAllowed(op, normalisedPath, kind);
    return [conditionNode(segments, op, coerceValue(value, kind, normalisedPath, op), dynamic)];
  }
  const entries = Object.entries(value);
  if (entries.length === 0) {
    throw new ApiQueryError('VALIDATION_FAILED', `The filter for "${normalisedPath}" names no operator.`, { field: normalisedPath });
  }
  return entries
    .filter(([, entry]) => entry !== null && entry !== undefined)
    .map(([rawOperator, entry]) => {
      const op = assertOperatorAllowed(rawOperator, normalisedPath, kind);
      return conditionNode(segments, op, coerceValue(entry, kind, normalisedPath, op), dynamic);
    });
}

/** Parses a boolean group. */
function parseGroup(key: GroupKey, rawGroup: unknown, schema: ApiQuerySchema | undefined, depth: number): FilterNode {
  if (depth >= API_QUERY_LIMITS.filterNestingLevels) {
    throw new ApiQueryError(
      'QUERY_NESTING_LIMIT_EXCEEDED',
      `"${key}" is nested ${depth + 1} levels deep; at most ${API_QUERY_LIMITS.filterNestingLevels} are allowed.`,
      { limit: API_QUERY_LIMITS.filterNestingLevels, actual: depth + 1 }
    );
  }
  const members = Array.isArray(rawGroup) ? rawGroup : [rawGroup];
  if (members.length > API_QUERY_LIMITS.filterGroupSize) {
    throw new ApiQueryError(
      'QUERY_NESTING_LIMIT_EXCEEDED',
      `"${key}" carries ${members.length} members; at most ${API_QUERY_LIMITS.filterGroupSize} are allowed.`,
      { limit: API_QUERY_LIMITS.filterGroupSize, actual: members.length }
    );
  }
  const children = members.map((member) => {
    if (!isPlainObject(member)) {
      throw new ApiQueryError('VALIDATION_FAILED', `Every member of "${key}" must be a filter object.`);
    }
    return parseFilterObject(member, schema, depth + 1);
  });
  return { kind: key === '$and' ? 'and' : 'or', children };
}

/** Parses one filter object, one level of the tree. */
function parseFilterObject(raw: Record<string, unknown>, schema: ApiQuerySchema | undefined, depth: number): FilterNode {
  const keys = Object.keys(raw).filter((key) => raw[key] !== null && raw[key] !== undefined);
  if (keys.length > API_QUERY_LIMITS.filterTopLevelKeys) {
    throw new ApiQueryError(
      'QUERY_NESTING_LIMIT_EXCEEDED',
      `The filter carries ${keys.length} keys; at most ${API_QUERY_LIMITS.filterTopLevelKeys} are allowed.`,
      { limit: API_QUERY_LIMITS.filterTopLevelKeys, actual: keys.length }
    );
  }
  const conditions: FilterNode[] = [];
  for (const key of keys) {
    if ((GROUP_KEYS as readonly string[]).includes(key)) {
      conditions.push(parseGroup(key as GroupKey, raw[key], schema, depth));
      continue;
    }
    const segments = parsePath(key);
    const field = resolveFilterField(key, schema);
    conditions.push(...parseConditionObject(segments, key, raw[key], field));
  }
  if (conditions.length === 0) {
    return { kind: 'and', children: [] };
  }
  if (conditions.length === 1) {
    return conditions[0]!;
  }
  return { kind: 'and', children: conditions };
}

function toFilterObject(raw: unknown): Record<string, unknown> | undefined {
  if (raw === undefined || raw === null || raw === '') {
    return undefined;
  }
  if (typeof raw === 'string') {
    try {
      const parsed = JSON.parse(raw);
      if (!isPlainObject(parsed)) throw new ApiQueryError('VALIDATION_FAILED', 'Expected a filter object.');
      return parsed;
    } catch (error) {
      if (error instanceof ApiQueryError) throw error;
      throw new ApiQueryError('VALIDATION_FAILED', 'The filter parameter is not valid JSON.');
    }
  }
  if (isPlainObject(raw)) {
    return raw;
  }
  throw new ApiQueryError('VALIDATION_FAILED', 'The filter parameter must be an object.');
}

export function validateFilterLimits(raw: unknown, schema?: ApiQuerySchema): void {
  const filter = toFilterObject(raw);
  if (!filter) {
    return;
  }
  parseFilterObject(filter, schema, 0);
}

export function parseFilter(raw: unknown, schema?: ApiQuerySchema): FilterNode | undefined {
  const filter = toFilterObject(raw);
  if (!filter) {
    return undefined;
  }
  return parseFilterObject(filter, schema, 0);
}
