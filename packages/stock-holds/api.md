# API report

## dist/index.d.cts

```ts
/** Quantities refer to one location, one item and one unit of measure. */
export interface StockHoldLevel {
  readonly onHand: string;
  readonly reserved: string;
  readonly safetyStock: string;
  readonly isUnlimited: boolean;
  readonly allowBackorder: boolean;
  /** Null means uncapped. Zero forbids any excess. */
  readonly backorderLimit: string | null;
}
/** Only the host can select the locked policy for negative on-hand stock. */
export type StockHoldStage = 'preview' | 'locked' | 'lockedAllowNegative';
export type StockHoldDecision = 'PERMITTED' | 'INSUFFICIENT_AVAILABLE' | 'BACKORDER_LIMIT_EXCEEDED' | 'NEGATIVE_ON_HAND';
/** Evaluate one new hold. A request may require stock but cannot enable backorders. */
export declare function checkStockHold(level: StockHoldLevel | null, requested: string, stage: StockHoldStage, requireStock: boolean): StockHoldDecision;
/** Apply a signed delta to a reserved total after the host has authorized the change. */
export declare function adjustReservedStock(reserved: string, delta: string): string;
```

## dist/index.d.ts

```ts
/** Quantities refer to one location, one item and one unit of measure. */
export interface StockHoldLevel {
  readonly onHand: string;
  readonly reserved: string;
  readonly safetyStock: string;
  readonly isUnlimited: boolean;
  readonly allowBackorder: boolean;
  /** Null means uncapped. Zero forbids any excess. */
  readonly backorderLimit: string | null;
}
/** Only the host can select the locked policy for negative on-hand stock. */
export type StockHoldStage = 'preview' | 'locked' | 'lockedAllowNegative';
export type StockHoldDecision = 'PERMITTED' | 'INSUFFICIENT_AVAILABLE' | 'BACKORDER_LIMIT_EXCEEDED' | 'NEGATIVE_ON_HAND';
/** Evaluate one new hold. A request may require stock but cannot enable backorders. */
export declare function checkStockHold(level: StockHoldLevel | null, requested: string, stage: StockHoldStage, requireStock: boolean): StockHoldDecision;
/** Apply a signed delta to a reserved total after the host has authorized the change. */
export declare function adjustReservedStock(reserved: string, delta: string): string;
```
