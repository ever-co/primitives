# API report

## dist/index.d.cts

```ts
export interface RecurringChange {
  readonly currency: string;
  /** Number of fractional places for posting, from 0 to 6. */
  readonly decimals: number;
  /** The recurring amount for the whole period under the old terms. */
  readonly previous: string;
  /** The recurring amount for the whole period under the new terms. */
  readonly next: string;
  /** Positive length in safe integer milliseconds. */
  readonly periodMs: number;
  /** Period end minus the change instant, in safe integer milliseconds. */
  readonly remainingMs: number;
}
export interface Proration {
  /** Fraction of the period still available, truncated to twelve places. */
  readonly share: string;
  readonly credit: string;
  readonly charge: string;
  /** The posted charge less the posted credit. Negative means credit due. */
  readonly net: string;
}
/** Credit unused time at the previous price and charge it at the next price. */
export declare function prorateChange(input: RecurringChange): Proration;
```

## dist/index.d.ts

```ts
export interface RecurringChange {
  readonly currency: string;
  /** Number of fractional places for posting, from 0 to 6. */
  readonly decimals: number;
  /** The recurring amount for the whole period under the old terms. */
  readonly previous: string;
  /** The recurring amount for the whole period under the new terms. */
  readonly next: string;
  /** Positive length in safe integer milliseconds. */
  readonly periodMs: number;
  /** Period end minus the change instant, in safe integer milliseconds. */
  readonly remainingMs: number;
}
export interface Proration {
  /** Fraction of the period still available, truncated to twelve places. */
  readonly share: string;
  readonly credit: string;
  readonly charge: string;
  /** The posted charge less the posted credit. Negative means credit due. */
  readonly net: string;
}
/** Credit unused time at the previous price and charge it at the next price. */
export declare function prorateChange(input: RecurringChange): Proration;
```
