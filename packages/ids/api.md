# API report

## dist/index.d.cts

```ts
type Entropy = Uint8Array | readonly number[];
/** Construct a ULID with an optional lowercase prefix. Supply ten fresh random bytes. */
export declare function sortableId(timestampMs: number, entropy: Entropy, prefix?: string): string;
/** Match a canonical ULID with exactly the requested prefix, or no prefix by default. */
export declare function isSortableId(value: unknown, prefix?: string): boolean;
/** Encode sixteen supplied random bytes with the UUIDv4 version and variant bits. */
export declare function uuidV4(entropy: Entropy): string;
/** Accept only canonical lowercase UUIDv4 strings. */
export declare function isUuidV4(value: unknown): boolean;
export {};
```

## dist/index.d.ts

```ts
type Entropy = Uint8Array | readonly number[];
/** Construct a ULID with an optional lowercase prefix. Supply ten fresh random bytes. */
export declare function sortableId(timestampMs: number, entropy: Entropy, prefix?: string): string;
/** Match a canonical ULID with exactly the requested prefix, or no prefix by default. */
export declare function isSortableId(value: unknown, prefix?: string): boolean;
/** Encode sixteen supplied random bytes with the UUIDv4 version and variant bits. */
export declare function uuidV4(entropy: Entropy): string;
/** Accept only canonical lowercase UUIDv4 strings. */
export declare function isUuidV4(value: unknown): boolean;
export {};
```
