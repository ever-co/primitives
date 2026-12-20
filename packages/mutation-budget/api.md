# API report

## dist/index.d.cts

```ts
export declare const MAX_BUDGET: number;
export declare const MAX_GRANT = 1000000;
export declare const MAX_PARTS = 16;
export type BudgetErrorCode = 'MUTATION_BUDGET_TOTAL_INVALID' | 'MUTATION_BUDGET_GRANT_INVALID' | 'MUTATION_BUDGET_PARTS_INVALID' | 'MUTATION_BUDGET_EXHAUSTED';
export interface Allocation {
  readonly start: number;
  readonly grant: number;
  readonly end: number;
}
/** Accounts for a single operation. Reserve capacity before requesting the associated writes. */
export declare class MutationBudget {
  #private;
  constructor(total: number);
  get total(): number;
  get allocated(): number;
  get remaining(): number;
  snapshot(): readonly [number, number];
  allocate(grant: number): Allocation;
  /** Gives each part the same share. The caller keeps all leftover capacity. */
  split(parts: number): readonly Allocation[];
  /** Test the grant limits and combined cost without reserving any rows. */
  fits(requests: readonly number[]): boolean;
  /** Count excess rows exactly, even when adding individually safe counts exceeds MAX_BUDGET. */
  shortfallFor(requests: readonly number[]): bigint;
}
```

## dist/index.d.ts

```ts
export declare const MAX_BUDGET: number;
export declare const MAX_GRANT = 1000000;
export declare const MAX_PARTS = 16;
export type BudgetErrorCode = 'MUTATION_BUDGET_TOTAL_INVALID' | 'MUTATION_BUDGET_GRANT_INVALID' | 'MUTATION_BUDGET_PARTS_INVALID' | 'MUTATION_BUDGET_EXHAUSTED';
export interface Allocation {
  readonly start: number;
  readonly grant: number;
  readonly end: number;
}
/** Accounts for a single operation. Reserve capacity before requesting the associated writes. */
export declare class MutationBudget {
  #private;
  constructor(total: number);
  get total(): number;
  get allocated(): number;
  get remaining(): number;
  snapshot(): readonly [number, number];
  allocate(grant: number): Allocation;
  /** Gives each part the same share. The caller keeps all leftover capacity. */
  split(parts: number): readonly Allocation[];
  /** Test the grant limits and combined cost without reserving any rows. */
  fits(requests: readonly number[]): boolean;
  /** Count excess rows exactly, even when adding individually safe counts exceeds MAX_BUDGET. */
  shortfallFor(requests: readonly number[]): bigint;
}
```
