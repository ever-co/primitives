# API report

## dist/index.d.cts

```ts
/** A nonempty half-open range and its complete compact array size in UTF-8 bytes. */
export interface JsonListRange {
  readonly start: number;
  readonly end: number;
  readonly bytes: number;
}
/**
 * Fit whole encoded values from one end of a list. A null budget requests the
 * entire list. Returns null for an empty list or when the first value cannot fit.
 */
export declare function fitJsonList(sizes: readonly number[], budget: number | null, keep?: 'head' | 'tail'): JsonListRange | null;
```

## dist/index.d.ts

```ts
/** A nonempty half-open range and its complete compact array size in UTF-8 bytes. */
export interface JsonListRange {
  readonly start: number;
  readonly end: number;
  readonly bytes: number;
}
/**
 * Fit whole encoded values from one end of a list. A null budget requests the
 * entire list. Returns null for an empty list or when the first value cannot fit.
 */
export declare function fitJsonList(sizes: readonly number[], budget: number | null, keep?: 'head' | 'tail'): JsonListRange | null;
```
