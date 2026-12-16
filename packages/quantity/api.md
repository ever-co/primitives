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
