// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';
import { MAX_BUDGET } from '@ever-co/mutation-budget';

export const MAX_ORDER = Number.MAX_SAFE_INTEGER;
export const MAX_NAME_BYTES = 63;
export const MIGRATION_KINDS = Object.freeze([
  'create-table', 'add-column', 'alter-column', 'add-index', 'backfill', 'drop-table',
] as const);
export type MigrationKind = typeof MIGRATION_KINDS[number];

export interface ProductClaim {
  readonly product: string;
  readonly tables: readonly string[];
}

export interface Applied {
  readonly order: number;
  readonly product: string;
  readonly checksum: string;
}

export interface Migration extends ProductClaim, Applied {
  readonly kind: MigrationKind;
  readonly budget: number;
}

type Refusal =
  | 'NAME_INVALID' | 'ORDER_INVALID' | 'CHECKSUM_INVALID' | 'KIND_INVALID'
  | 'DUPLICATE_ORDER' | 'MISSING_PRODUCT' | 'PRODUCT_NOT_ALLOWED'
  | 'TABLE_CLAIM_CONFLICT' | 'CONCEPT_CLAIM_CONFLICT' | 'HISTORY_MISMATCH'
  | 'CHECKSUM_MISMATCH' | 'OWNER_MISMATCH' | 'UNOWNED_MIGRATION'
  | 'BUDGET_MISSING' | 'BUDGET_INVALID' | 'TABLE_UNLISTED' | 'DUPLICATE_DECLARATION';

export type LedgerErrorCode = `MIGRATION_LEDGER_${Refusal}`;

function refuse(code: Refusal): never {
  throw new DomainError<LedgerErrorCode>(`MIGRATION_LEDGER_${code}`, 'Invalid migration ledger entry.');
}

function validateName(value: string, product = false): void {
  const pattern = product ? /^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$/ : /^[a-z][a-z0-9_]*$/;
  if (typeof value !== 'string' || value.length > MAX_NAME_BYTES || !pattern.test(value)) refuse('NAME_INVALID');
}

function names(values: readonly string[]): readonly string[] {
  if (!Array.isArray(values)) refuse('NAME_INVALID');
  const unique = new Set<string>();
  for (const value of values) {
    validateName(value);
    unique.add(value);
  }
  return Object.freeze([...unique].sort());
}

function under(table: string, concept: string): boolean {
  return table === concept || table.startsWith(concept + '_');
}

export function migrationId(entry: Migration): string {
  return String(entry.order).padStart(6, '0') + '-' + entry.product + '-' + entry.kind;
}

/** One release's explicit table declarations and accepted migration history. */
export class Ledger {
  readonly #declared = new Map<string, Set<string>>();
  readonly #owners = new Map<string, string>();
  readonly #concepts = new Map<string, string>();
  readonly #migrations = new Map<number, Migration>();

  constructor(claims: readonly ProductClaim[]) {
    if (!Array.isArray(claims) || claims.length === 0) refuse('MISSING_PRODUCT');
    const seen = new Set<string>();
    for (const claim of claims) {
      const { product, tables } = claim ?? {};
      validateName(product, true);
      if (this.#declared.has(product)) refuse('DUPLICATE_DECLARATION');
      const list = names(tables);
      for (const table of list) {
        if (seen.has(table)) refuse('DUPLICATE_DECLARATION');
        seen.add(table);
      }
      this.#declared.set(product, new Set(list));
    }
  }

  products(): readonly string[] {
    return [...this.#declared.keys()].sort();
  }

  mapConcept(concept: string, product: string): void {
    validateName(concept);
    this.#requireOwner(product);
    const previous = this.#concepts.get(concept);
    if (previous !== undefined && previous !== product) refuse('CONCEPT_CLAIM_CONFLICT');
    for (const [table, owner] of this.#owners) {
      if (owner !== product && under(table, concept)) refuse('CONCEPT_CLAIM_CONFLICT');
    }
    this.#concepts.set(concept, product);
  }

  register(entry: Migration): void {
    const { product, order, budget, checksum, kind, tables: input } = entry;
    validateName(product, true);
    if (!Number.isSafeInteger(order) || order < 0) refuse('ORDER_INVALID');
    if (budget === undefined || budget === null) refuse('BUDGET_MISSING');
    if (!Number.isSafeInteger(budget) || budget < 1 || budget > MAX_BUDGET) refuse('BUDGET_INVALID');
    if (typeof checksum !== 'string' || !/^[a-f0-9]{64}$/.test(checksum)) refuse('CHECKSUM_INVALID');
    if (!MIGRATION_KINDS.includes(kind)) refuse('KIND_INVALID');
    const tables = names(input);
    if (tables.length === 0) refuse('NAME_INVALID');
    const declared = this.#requireOwner(product);
    if (this.#migrations.has(order)) refuse('DUPLICATE_ORDER');
    for (const table of tables) {
      for (const [concept, owner] of this.#concepts) {
        if (owner !== product && under(table, concept)) refuse('CONCEPT_CLAIM_CONFLICT');
      }
      const owner = this.#owners.get(table);
      if (owner !== undefined && owner !== product) refuse('TABLE_CLAIM_CONFLICT');
      if (!declared.has(table)) refuse('TABLE_UNLISTED');
    }
    for (const table of tables) this.#owners.set(table, product);
    this.#migrations.set(order, Object.freeze({ product, order, checksum, kind, budget, tables }));
  }

  ownerOfMigration(order: number): string | undefined {
    return this.#migrations.get(order)?.product;
  }

  ownerOfTable(table: string): string | undefined {
    return this.#owners.get(table);
  }

  tablesOf(product: string): readonly string[] {
    return [...this.#owners].filter(([, owner]) => owner === product).map(([table]) => table).sort();
  }

  declaredTables(product: string): readonly string[] {
    return [...(this.#declared.get(product) ?? [])];
  }

  patternWarning(product: string, table: string): string | undefined {
    const list = this.#declared.get(product);
    if (!list) return undefined;
    if ([...list].some(name => table.startsWith(name + '_')) ||
      [...this.#concepts].some(([name, owner]) => owner === product && table.startsWith(name + '_'))) {
      return `${table} matches a name pattern of tables owned by ${product}. Declare it explicitly.`;
    }
    return undefined;
  }

  planFor(product: string): readonly Migration[] {
    return this.#ordered().filter(entry => entry.product === product);
  }

  /** Return only the unapplied suffix of a verified full-history prefix. */
  missing(applied: readonly Applied[]): readonly Migration[] {
    const ordered = this.#ordered();
    if (!Array.isArray(applied)) refuse('HISTORY_MISMATCH');
    const length = applied.length;
    if (!Number.isSafeInteger(length) || length < 0) refuse('HISTORY_MISMATCH');
    for (let i = 0; i < length; i++) {
      const record = applied[i];
      if (!record) refuse('HISTORY_MISMATCH');
      const { order, checksum, product } = record;
      if (applied.length !== length) refuse('HISTORY_MISMATCH');
      if (!this.#migrations.has(order)) refuse('UNOWNED_MIGRATION');
      const expected = ordered[i];
      if (!expected || expected.order !== order) refuse('HISTORY_MISMATCH');
      if (expected.checksum !== checksum) refuse('CHECKSUM_MISMATCH');
      if (expected.product !== product) refuse('OWNER_MISMATCH');
    }
    return ordered.slice(length);
  }

  report(): string {
    const lines = ['products: ' + this.products().join(', ')];
    for (const table of [...this.#owners.keys()].sort()) {
      lines.push(`table ${table} owned by ${this.#owners.get(table)}`);
    }
    for (const entry of this.#ordered()) {
      lines.push(`migration ${entry.order} owned by ${entry.product} (${migrationId(entry)})`);
    }
    return lines.join('\n') + '\n';
  }

  #ordered(): Migration[] {
    return [...this.#migrations.values()].sort((a, b) => a.order - b.order);
  }

  #requireOwner(product: string): Set<string> {
    const declared = this.#declared.get(product);
    if (!declared) refuse('PRODUCT_NOT_ALLOWED');
    return declared;
  }
}
