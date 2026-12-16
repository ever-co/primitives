// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD
import type { DynamicQueryFieldRef } from './query-ast.js';
import type { ApiQueryFieldKind, ApiQuerySchema } from './query-schema.js';

/** What a resolver answers about one of its fields on one resource. */
export interface DynamicQueryField {
  /** The value kind, which decides the operators a filter on the field accepts. */
  readonly kind: ApiQueryFieldKind;
  readonly filterable: boolean;
  readonly sortable: boolean;
}

export interface DynamicQueryFieldResolver {
  resolve(resource: string, key: string): DynamicQueryField | undefined;
}

/** A path a bound resolver answers: the field it names, and what the resolver says about it. */
export interface ResolvedDynamicQueryField {
  readonly ref: DynamicQueryFieldRef;
  readonly field: DynamicQueryField;
}

/** A prefix is one lower-camel word: `cf`. */
const PREFIX_PATTERN = /^[a-z][a-zA-Z0-9]*$/;

/** A key is one word of letters, digits and underscores, so it can never name a second path segment. */
const KEY_PATTERN = /^[A-Za-z][A-Za-z0-9_]*$/;

/** The width of the key columns dynamic fields are stored under. */
const KEY_MAX_LENGTH = 64;

/** One registration of a resolver: what its release closure removes, and nothing registered after it. */
interface DynamicQueryFieldBinding {
  readonly resolver: DynamicQueryFieldResolver;
}

/** Create a separate registry for each independent host or request. */
export class DynamicQueryFields {
  readonly #bindings = new Map<string, DynamicQueryFieldBinding>();
  register(prefix: string, resolver: DynamicQueryFieldResolver): () => void {
    if (!PREFIX_PATTERN.test(prefix)) {
      throw new Error(`"${prefix}" is not a dynamic query field prefix: it is one lower-camel word.`);
    }
    if (this.#bindings.has(prefix)) {
      throw new Error(`Dynamic query fields "${prefix}." are registered twice`);
    }
    const binding = { resolver };
    this.#bindings.set(prefix, binding);
    return () => {
      if (this.#bindings.get(prefix) === binding) this.#bindings.delete(prefix);
    };
  }
  get(prefix: string): DynamicQueryFieldResolver | undefined {
    return this.#bindings.get(prefix)?.resolver;
  }
}

export function isDynamicQueryFieldKey(key: string): boolean {
  if (key.length > KEY_MAX_LENGTH) {
    return false;
  }
  return KEY_PATTERN.test(key);
}

export function findDynamicQueryField(path: string, schema?: ApiQuerySchema): ResolvedDynamicQueryField | undefined {
  if (!schema) {
    return undefined;
  }
  const separator = path.indexOf('.');
  if (separator < 0) {
    return undefined;
  }
  const prefix = path.slice(0, separator);
  const key = path.slice(separator + 1);
  const resolver = schema.dynamicFields?.get(prefix);
  if (!resolver) {
    return undefined;
  }
  if (!isDynamicQueryFieldKey(key)) {
    return undefined;
  }
  const field = resolver.resolve(schema.resource, key);
  if (!field) {
    return undefined;
  }
  return { ref: { prefix, key, resource: schema.resource }, field };
}

/** The dynamic field a path names, when its resolver allows the given use of it. */
function findDynamicFieldAllowing(
  use: 'filterable' | 'sortable',
  path: string,
  schema?: ApiQuerySchema
): ResolvedDynamicQueryField | undefined {
  const found = findDynamicQueryField(path, schema);
  if (!found) {
    return undefined;
  }
  if (!found.field[use]) {
    return undefined;
  }
  return found;
}

export function findDynamicFilterField(path: string, schema?: ApiQuerySchema): ResolvedDynamicQueryField | undefined {
  return findDynamicFieldAllowing('filterable', path, schema);
}

export function findDynamicSortField(path: string, schema?: ApiQuerySchema): ResolvedDynamicQueryField | undefined {
  return findDynamicFieldAllowing('sortable', path, schema);
}
