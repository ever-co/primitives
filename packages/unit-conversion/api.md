# API report

## dist/index.d.cts

```ts
export interface UnitConversion {
  readonly value: string;
  readonly exceedsInputWidth: boolean;
}
/** Convert between units in one family. Round ties away from zero at the target scale. */
export declare function convertUnits(value: string, fromFactor: string, toFactor: string, decimalPlaces: number): UnitConversion;
```

## dist/index.d.ts

```ts
export interface UnitConversion {
  readonly value: string;
  readonly exceedsInputWidth: boolean;
}
/** Convert between units in one family. Round ties away from zero at the target scale. */
export declare function convertUnits(value: string, fromFactor: string, toFactor: string, decimalPlaces: number): UnitConversion;
```
