# API report

## dist/index.d.cts

```ts
export type SlugProfile = 'compact' | 'separated' | 'identifier' | 'fold' | 'international';
export interface SlugBounds {
  readonly minLength?: number;
  readonly maxLength?: number;
}
export type SlugViolation = 'too_short' | 'too_long' | 'character' | 'edge' | 'repeated';
/** Select the profile explicitly when preserving a stored identifier. The result can be empty. */
export declare function slugify(input: string, profile: SlugProfile): string;
/** Check strict lowercase ASCII segments. Length is measured in UTF-16 code units. */
export declare function slugViolation(value: string, bounds?: SlugBounds): SlugViolation | null;
/** Limit a strict slug without leaving a trailing hyphen. An empty input stays empty. */
export declare function truncateSlug(value: string, maxLength: number): string;
/** Stable label for a host fallback. This short hash cannot guarantee uniqueness. */
export declare function slugHash(value: string): string;
```

## dist/index.d.ts

```ts
export type SlugProfile = 'compact' | 'separated' | 'identifier' | 'fold' | 'international';
export interface SlugBounds {
  readonly minLength?: number;
  readonly maxLength?: number;
}
export type SlugViolation = 'too_short' | 'too_long' | 'character' | 'edge' | 'repeated';
/** Select the profile explicitly when preserving a stored identifier. The result can be empty. */
export declare function slugify(input: string, profile: SlugProfile): string;
/** Check strict lowercase ASCII segments. Length is measured in UTF-16 code units. */
export declare function slugViolation(value: string, bounds?: SlugBounds): SlugViolation | null;
/** Limit a strict slug without leaving a trailing hyphen. An empty input stays empty. */
export declare function truncateSlug(value: string, maxLength: number): string;
/** Stable label for a host fallback. This short hash cannot guarantee uniqueness. */
export declare function slugHash(value: string): string;
```
