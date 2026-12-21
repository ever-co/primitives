# API report

## dist/index.d.cts

```ts
export type ResetPolicy = 'NEVER' | 'DAILY' | 'MONTHLY' | 'YEARLY';
export interface SeriesCounter {
  readonly nextValue: number;
  readonly lastResetAt: string | null;
}
export type SeriesInput = SeriesCounter & {
  readonly active: boolean;
  readonly prefix: string;
  readonly padding: number;
  readonly step: number;
  readonly policy: ResetPolicy;
  readonly at: string;
} & ({
  readonly action: 'allocate' | 'reset';
} | {
  readonly action: 'advance';
  readonly target: number;
});
export interface SeriesPlan {
  readonly observed: SeriesCounter;
  readonly replacement: SeriesCounter;
  readonly period: 'unchanged' | 'started' | 'restarted';
  readonly issued: {
    readonly value: number;
    readonly formatted: string;
  } | null;
}
/** Plan a single operation. Only the host can commit the replacement and issue a number. */
export declare function planNumberSeries(input: SeriesInput): SeriesPlan;
```

## dist/index.d.ts

```ts
export type ResetPolicy = 'NEVER' | 'DAILY' | 'MONTHLY' | 'YEARLY';
export interface SeriesCounter {
  readonly nextValue: number;
  readonly lastResetAt: string | null;
}
export type SeriesInput = SeriesCounter & {
  readonly active: boolean;
  readonly prefix: string;
  readonly padding: number;
  readonly step: number;
  readonly policy: ResetPolicy;
  readonly at: string;
} & ({
  readonly action: 'allocate' | 'reset';
} | {
  readonly action: 'advance';
  readonly target: number;
});
export interface SeriesPlan {
  readonly observed: SeriesCounter;
  readonly replacement: SeriesCounter;
  readonly period: 'unchanged' | 'started' | 'restarted';
  readonly issued: {
    readonly value: number;
    readonly formatted: string;
  } | null;
}
/** Plan a single operation. Only the host can commit the replacement and issue a number. */
export declare function planNumberSeries(input: SeriesInput): SeriesPlan;
```
