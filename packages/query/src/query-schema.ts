// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD
import type { DynamicQueryFields } from './dynamic-query-fields.js';

/** The value domain of a filterable field, as the resource's metadata declares it. */
export type ApiQueryFieldKind = 'ID' | 'STRING' | 'NUMBER' | 'DECIMAL' | 'BOOLEAN' | 'DATE' | 'ENUM' | 'JSON';

export interface ApiQuerySchema {
  /** The public name: `role`, never a storage-qualified name. */
  readonly resource: string;
  /** Fields a caller may filter on. A dotted entry is a one-level relation path. */
  readonly filterable?: readonly string[];
  /** Fields a caller may sort by. Sorting and filtering are independent allow-lists. */
  readonly sortable?: readonly string[];
  /** Paths a caller may ask for in a sparse fieldset. */
  readonly selectable?: readonly string[];
  /** Relations a caller may expand, as dotted paths. */
  readonly expandable?: readonly string[];
  /** Fields the free-text parameter searches. */
  readonly searchable?: readonly string[];
  /** The sort applied when a caller asks for none. Required for cursor pagination. */
  readonly defaultSort?: readonly string[];
  /** The kind of each filterable field, which decides the operators it accepts. */
  readonly kinds?: Readonly<Record<string, ApiQueryFieldKind>>;
  /** The page size used when a caller asks for none. Twenty when unset. */
  readonly defaultPageSize?: number;
  /** The largest page a caller may ask for. One hundred when unset, never above it. */
  readonly maxPageSize?: number;
  /** Set when counting the filtered set is an estimate rather than an exact count. */
  readonly totalIsApproximate?: boolean;
  /** The host supplies only the field resolvers visible in this scope. */
  readonly dynamicFields?: Pick<DynamicQueryFields, 'get'>;
}

const kinds = new Set(['ID', 'STRING', 'NUMBER', 'DECIMAL', 'BOOLEAN', 'DATE', 'ENUM', 'JSON']);

/** Check host metadata before passing it to the parsers. Trust only host-provided resolvers. */
export function isApiQuerySchema(value: unknown): value is ApiQuerySchema {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const v = value as Partial<ApiQuerySchema>;
  if (typeof v.resource !== 'string' || !v.resource.trim()) return false;
  const lists = [v.filterable, v.sortable, v.selectable, v.expandable, v.searchable, v.defaultSort];
  if (!lists.slice(0, 4).some(Array.isArray) ||
      !lists.every(list => list === undefined || (Array.isArray(list) &&
        list.every(field => typeof field === 'string' && field.trim().length > 0)))) return false;
  if (v.kinds !== undefined && (!v.kinds || typeof v.kinds !== 'object' || Array.isArray(v.kinds) ||
      !Object.values(v.kinds).every(kind => kinds.has(kind)))) return false;
  return [v.defaultPageSize, v.maxPageSize].every(n => n === undefined || (Number.isSafeInteger(n) && n > 0)) &&
    (v.totalIsApproximate === undefined || typeof v.totalIsApproximate === 'boolean') &&
    (v.dynamicFields === undefined || typeof v.dynamicFields?.get === 'function');
}
