# API report

## dist/index.d.cts

```ts
export declare const MAX_ORDER: number;
export declare const MAX_NAME_BYTES = 63;
export declare const MIGRATION_KINDS: readonly ["create-table", "add-column", "alter-column", "add-index", "backfill", "drop-table"];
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
type Refusal = 'NAME_INVALID' | 'ORDER_INVALID' | 'CHECKSUM_INVALID' | 'KIND_INVALID' | 'DUPLICATE_ORDER' | 'MISSING_PRODUCT' | 'PRODUCT_NOT_ALLOWED' | 'TABLE_CLAIM_CONFLICT' | 'CONCEPT_CLAIM_CONFLICT' | 'HISTORY_MISMATCH' | 'CHECKSUM_MISMATCH' | 'OWNER_MISMATCH' | 'UNOWNED_MIGRATION' | 'BUDGET_MISSING' | 'BUDGET_INVALID' | 'TABLE_UNLISTED' | 'DUPLICATE_DECLARATION';
export type LedgerErrorCode = `MIGRATION_LEDGER_${Refusal}`;
export declare function migrationId(entry: Migration): string;
/** One release's explicit table declarations and accepted migration history. */
export declare class Ledger {
  #private;
  constructor(claims: readonly ProductClaim[]);
  products(): readonly string[];
  mapConcept(concept: string, product: string): void;
  register(entry: Migration): void;
  ownerOfMigration(order: number): string | undefined;
  ownerOfTable(table: string): string | undefined;
  tablesOf(product: string): readonly string[];
  declaredTables(product: string): readonly string[];
  patternWarning(product: string, table: string): string | undefined;
  planFor(product: string): readonly Migration[];
  /** Return only the unapplied suffix of a verified full-history prefix. */
  missing(applied: readonly Applied[]): readonly Migration[];
  report(): string;
}
export {};
```

## dist/index.d.ts

```ts
export declare const MAX_ORDER: number;
export declare const MAX_NAME_BYTES = 63;
export declare const MIGRATION_KINDS: readonly ["create-table", "add-column", "alter-column", "add-index", "backfill", "drop-table"];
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
type Refusal = 'NAME_INVALID' | 'ORDER_INVALID' | 'CHECKSUM_INVALID' | 'KIND_INVALID' | 'DUPLICATE_ORDER' | 'MISSING_PRODUCT' | 'PRODUCT_NOT_ALLOWED' | 'TABLE_CLAIM_CONFLICT' | 'CONCEPT_CLAIM_CONFLICT' | 'HISTORY_MISMATCH' | 'CHECKSUM_MISMATCH' | 'OWNER_MISMATCH' | 'UNOWNED_MIGRATION' | 'BUDGET_MISSING' | 'BUDGET_INVALID' | 'TABLE_UNLISTED' | 'DUPLICATE_DECLARATION';
export type LedgerErrorCode = `MIGRATION_LEDGER_${Refusal}`;
export declare function migrationId(entry: Migration): string;
/** One release's explicit table declarations and accepted migration history. */
export declare class Ledger {
  #private;
  constructor(claims: readonly ProductClaim[]);
  products(): readonly string[];
  mapConcept(concept: string, product: string): void;
  register(entry: Migration): void;
  ownerOfMigration(order: number): string | undefined;
  ownerOfTable(table: string): string | undefined;
  tablesOf(product: string): readonly string[];
  declaredTables(product: string): readonly string[];
  patternWarning(product: string, table: string): string | undefined;
  planFor(product: string): readonly Migration[];
  /** Return only the unapplied suffix of a verified full-history prefix. */
  missing(applied: readonly Applied[]): readonly Migration[];
  report(): string;
}
export {};
```
