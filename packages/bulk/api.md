# API report

## dist/index.d.cts

```ts
export type BulkOperation = 'create' | 'update' | 'delete' | 'upsert';
export interface BulkLimits {
  readonly cap?: number;
  readonly required?: Partial<Readonly<Record<BulkOperation, readonly string[]>>>;
}
export interface PendingItem {
  readonly index: number;
  readonly operation: BulkOperation;
}
export type BulkIssue = {
  readonly index: number;
} & ({
  readonly reason: 'invalidItem';
  readonly field: null;
} | {
  readonly reason: 'invalidOperation';
  readonly field: 'op';
} | {
  readonly reason: 'missingField';
  readonly field: string;
});
export interface BulkPlan {
  readonly mode: 'upsert' | 'replace';
  readonly atomic: boolean;
  readonly dryRun: boolean;
  readonly total: number;
  readonly strategy: 'refuse' | 'preview' | 'atomic' | 'individual';
  readonly pending: readonly PendingItem[];
  readonly issues: readonly BulkIssue[];
}
/** Inspect a decoded request without reading a clock, running handlers or retaining item values. */
export declare function planBulk(request: unknown, limits?: BulkLimits): BulkPlan;
```

## dist/index.d.ts

```ts
export type BulkOperation = 'create' | 'update' | 'delete' | 'upsert';
export interface BulkLimits {
  readonly cap?: number;
  readonly required?: Partial<Readonly<Record<BulkOperation, readonly string[]>>>;
}
export interface PendingItem {
  readonly index: number;
  readonly operation: BulkOperation;
}
export type BulkIssue = {
  readonly index: number;
} & ({
  readonly reason: 'invalidItem';
  readonly field: null;
} | {
  readonly reason: 'invalidOperation';
  readonly field: 'op';
} | {
  readonly reason: 'missingField';
  readonly field: string;
});
export interface BulkPlan {
  readonly mode: 'upsert' | 'replace';
  readonly atomic: boolean;
  readonly dryRun: boolean;
  readonly total: number;
  readonly strategy: 'refuse' | 'preview' | 'atomic' | 'individual';
  readonly pending: readonly PendingItem[];
  readonly issues: readonly BulkIssue[];
}
/** Inspect a decoded request without reading a clock, running handlers or retaining item values. */
export declare function planBulk(request: unknown, limits?: BulkLimits): BulkPlan;
```
