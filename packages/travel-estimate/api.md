# API report

## dist/index.d.cts

```ts
/** An explicit speed, route length multiplier and inclusive duration bounds. */
export interface TravelPolicy {
  /** Positive whole metres per hour. */
  readonly speedMetersPerHour: number;
  /** Positive thousandths of the input distance. Use 1000 for the original distance. */
  readonly detourPermille: number;
  readonly minSeconds: number;
  readonly maxSeconds: number;
}
/** Round travel time up once and clamp to whole seconds. Invalid input throws RangeError. */
export declare function estimateTravelSeconds(distanceMm: number, policy: TravelPolicy): number;
```

## dist/index.d.ts

```ts
/** An explicit speed, route length multiplier and inclusive duration bounds. */
export interface TravelPolicy {
  /** Positive whole metres per hour. */
  readonly speedMetersPerHour: number;
  /** Positive thousandths of the input distance. Use 1000 for the original distance. */
  readonly detourPermille: number;
  readonly minSeconds: number;
  readonly maxSeconds: number;
}
/** Round travel time up once and clamp to whole seconds. Invalid input throws RangeError. */
export declare function estimateTravelSeconds(distanceMm: number, policy: TravelPolicy): number;
```
