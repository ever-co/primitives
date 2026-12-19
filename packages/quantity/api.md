# API report

## dist/index.d.cts

```ts
import { DomainError } from "@ever-co/errors";
export type QuantityErrorCode = 'INVALID_SCALE' | 'INVALID_QUANTITY' | 'INVALID_BALANCE' | 'INVALID_ACTION' | 'UNAVAILABLE' | 'HOLD_MISSING';
export declare class QuantityError extends DomainError<QuantityErrorCode> {
  constructor(code: QuantityErrorCode);
}
/** Parse an unsigned decimal exactly. Reject excess fractional digits, even zeroes. */
export declare function toBaseUnits(value: string, scale: number): number;
/** Format unsigned base units with exactly the requested number of decimal places. */
export declare function fromBaseUnits(units: number, scale: number): string;
/** The answer to `compare`: -1 when the first count is smaller, 0 when equal, 1 when larger. */
export type Ordering = -1 | 0 | 1;
/** Add two unit counts. A total outside the range is refused with `INVALID_QUANTITY`, never wrapped or rounded. */
export declare function add(left: number, right: number): number;
/** Take each unit count of a list from the first one, in order. An empty list is the identity. A negative
result inside the range is an answer, not a failure; the caller that owns a stock floor refuses it there. */
export declare function subtract(minuend: number, subtrahends: readonly number[]): number;
/** Add a list of unit counts. `sum([])` is zero, the same start a fold uses. The running total stays inside
the contract at every step, so no intermediate is wider than the published result. */
export declare function sum(values: readonly number[]): number;
/** Order two unit counts: -1 when the first is smaller, 0 when they are equal, 1 when it is larger. */
export declare function compare(left: number, right: number): Ordering;
/** Turn a unit count into the same amount in the opposite direction. The range is symmetric, so the answer of
an in-range input is always in range and `negate(negate(value))` is `value`. */
export declare function negate(value: number): number;
export interface StockBalance {
  readonly onHand: number;
  readonly held: number;
  readonly protected: number;
}
export interface StockChange {
  readonly kind: 'hold' | 'release' | 'consume';
  readonly units: number;
}
/** Return the unheld units above the protected floor. */
export declare function availableUnits(balance: StockBalance): number;
/** Compute one stock transition. The host checks eligibility of the specific hold. */
export declare function applyStockChange(balance: StockBalance, change: StockChange): StockBalance;
/** Apply changes to one balance in order. Return only the final balance or throw the first failure. */
export declare function planStockChanges(balance: StockBalance, changes: readonly StockChange[]): StockBalance;
```

## dist/index.d.ts

```ts
import { DomainError } from "@ever-co/errors";
export type QuantityErrorCode = 'INVALID_SCALE' | 'INVALID_QUANTITY' | 'INVALID_BALANCE' | 'INVALID_ACTION' | 'UNAVAILABLE' | 'HOLD_MISSING';
export declare class QuantityError extends DomainError<QuantityErrorCode> {
  constructor(code: QuantityErrorCode);
}
/** Parse an unsigned decimal exactly. Reject excess fractional digits, even zeroes. */
export declare function toBaseUnits(value: string, scale: number): number;
/** Format unsigned base units with exactly the requested number of decimal places. */
export declare function fromBaseUnits(units: number, scale: number): string;
/** The answer to `compare`: -1 when the first count is smaller, 0 when equal, 1 when larger. */
export type Ordering = -1 | 0 | 1;
/** Add two unit counts. A total outside the range is refused with `INVALID_QUANTITY`, never wrapped or rounded. */
export declare function add(left: number, right: number): number;
/** Take each unit count of a list from the first one, in order. An empty list is the identity. A negative
result inside the range is an answer, not a failure; the caller that owns a stock floor refuses it there. */
export declare function subtract(minuend: number, subtrahends: readonly number[]): number;
/** Add a list of unit counts. `sum([])` is zero, the same start a fold uses. The running total stays inside
the contract at every step, so no intermediate is wider than the published result. */
export declare function sum(values: readonly number[]): number;
/** Order two unit counts: -1 when the first is smaller, 0 when they are equal, 1 when it is larger. */
export declare function compare(left: number, right: number): Ordering;
/** Turn a unit count into the same amount in the opposite direction. The range is symmetric, so the answer of
an in-range input is always in range and `negate(negate(value))` is `value`. */
export declare function negate(value: number): number;
export interface StockBalance {
  readonly onHand: number;
  readonly held: number;
  readonly protected: number;
}
export interface StockChange {
  readonly kind: 'hold' | 'release' | 'consume';
  readonly units: number;
}
/** Return the unheld units above the protected floor. */
export declare function availableUnits(balance: StockBalance): number;
/** Compute one stock transition. The host checks eligibility of the specific hold. */
export declare function applyStockChange(balance: StockBalance, change: StockChange): StockBalance;
/** Apply changes to one balance in order. Return only the final balance or throw the first failure. */
export declare function planStockChanges(balance: StockBalance, changes: readonly StockChange[]): StockBalance;
```
