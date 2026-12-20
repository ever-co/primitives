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
/** Scale a unit count by the exact ratio `numerator / denominator`, answering only when the division is exact. A ratio that leaves a remainder is a result the given precision cannot state, so it is refused with `INVALID_QUANTITY` rather than rounded, and the rounding stays with the caller. The product reaches `(2^53 - 1)^2 = 81129638414606663680000205281`, which a `number` cannot hold exactly and a `BigInt` can, so the ratio is measured on `BigInt` and the published count is refused unless it is inside `-MAX_UNITS` through `MAX_UNITS`. */
export declare function multiplyRatio(value: number, numerator: number, denominator: number): number;
/**
 * Share a unit count across one lot per weight, in proportion to the weights and exactly. The rule is stated in
 * `spec/quantity/README.md` and carried by the `allocate` rows of `spec/quantity/vectors/examples.json`, which both
 * twins run:
 *
 * - the count is shared at its magnitude: every lot gets `|total| * weight / weightTotal` truncated down, so no lot
 *   is rounded up past the share its own weight buys;
 * - the leftover units - always fewer than the number of lots - go one each to the lots with the largest
 *   remainders, ranked remainder first, then the larger weight, then the earlier lot: the ranking the money kit
 *   publishes for `Money.allocate`;
 * - a zero total answers zero in every lot, and a weight of zero is a lot that gets nothing and never borrows a
 *   unit;
 * - a negative total is shared as its magnitude and every lot comes back negative, so `allocate(-total, weights)`
 *   is `allocate(total, weights)` negated lot for lot - the money kit's own reading, which is why a reversal lands
 *   its rounding on the same lots the positive split does;
 * - a weight total larger than the count being shared is an answer, not a refusal: each lot gets its own floor and
 *   the leftover is still ranked by remainder, so `allocate(2, [10, 20])` is `[1, 1]`;
 * - an empty weight list, an all-zero weight list, a negative weight, a count outside `-MAX_UNITS` through
 *   `MAX_UNITS` or a weight total above `MAX_UNITS` is `INVALID_QUANTITY`.
 *
 * The answer always sums to `total`, and no lot differs from the floor of its exact signed share by more than one
 * unit. The exact split into `parts` equal lots is one weight per lot: `allocate(total, Array.from({ length: parts }, () => 1))`.
 */
export declare function allocate(total: number, weights: readonly number[]): number[];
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
/** Scale a unit count by the exact ratio `numerator / denominator`, answering only when the division is exact. A ratio that leaves a remainder is a result the given precision cannot state, so it is refused with `INVALID_QUANTITY` rather than rounded, and the rounding stays with the caller. The product reaches `(2^53 - 1)^2 = 81129638414606663680000205281`, which a `number` cannot hold exactly and a `BigInt` can, so the ratio is measured on `BigInt` and the published count is refused unless it is inside `-MAX_UNITS` through `MAX_UNITS`. */
export declare function multiplyRatio(value: number, numerator: number, denominator: number): number;
/**
 * Share a unit count across one lot per weight, in proportion to the weights and exactly. The rule is stated in
 * `spec/quantity/README.md` and carried by the `allocate` rows of `spec/quantity/vectors/examples.json`, which both
 * twins run:
 *
 * - the count is shared at its magnitude: every lot gets `|total| * weight / weightTotal` truncated down, so no lot
 *   is rounded up past the share its own weight buys;
 * - the leftover units - always fewer than the number of lots - go one each to the lots with the largest
 *   remainders, ranked remainder first, then the larger weight, then the earlier lot: the ranking the money kit
 *   publishes for `Money.allocate`;
 * - a zero total answers zero in every lot, and a weight of zero is a lot that gets nothing and never borrows a
 *   unit;
 * - a negative total is shared as its magnitude and every lot comes back negative, so `allocate(-total, weights)`
 *   is `allocate(total, weights)` negated lot for lot - the money kit's own reading, which is why a reversal lands
 *   its rounding on the same lots the positive split does;
 * - a weight total larger than the count being shared is an answer, not a refusal: each lot gets its own floor and
 *   the leftover is still ranked by remainder, so `allocate(2, [10, 20])` is `[1, 1]`;
 * - an empty weight list, an all-zero weight list, a negative weight, a count outside `-MAX_UNITS` through
 *   `MAX_UNITS` or a weight total above `MAX_UNITS` is `INVALID_QUANTITY`.
 *
 * The answer always sums to `total`, and no lot differs from the floor of its exact signed share by more than one
 * unit. The exact split into `parts` equal lots is one weight per lot: `allocate(total, Array.from({ length: parts }, () => 1))`.
 */
export declare function allocate(total: number, weights: readonly number[]): number[];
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
