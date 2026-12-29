# API report

## dist/index.d.cts

```ts
export interface StockLayerPlan {
  /** Quantities taken from the consumed prefix of the caller's ordered layers. */
  readonly picks: readonly string[];
  /** Part of the request still to be covered. */
  readonly uncovered: string;
}
/** Plan one outbound movement. Supply open quantities in the order to consume. */
export declare function pickStockLayers(requested: string, available: readonly string[]): StockLayerPlan;
```

## dist/index.d.ts

```ts
export interface StockLayerPlan {
  /** Quantities taken from the consumed prefix of the caller's ordered layers. */
  readonly picks: readonly string[];
  /** Part of the request still to be covered. */
  readonly uncovered: string;
}
/** Plan one outbound movement. Supply open quantities in the order to consume. */
export declare function pickStockLayers(requested: string, available: readonly string[]): StockLayerPlan;
```
