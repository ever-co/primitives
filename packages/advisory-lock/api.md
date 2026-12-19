# API report

## dist/index.d.cts

```ts
import { DomainError } from "@ever-co/errors";
export type AdvisoryLockErrorCode = 'LOCK_DOMAIN_INVALID' | 'LOCK_MEMBER_INVALID' | 'LOCK_REGISTRY_VERSION_UNSUPPORTED' | 'LOCK_REGISTRY_SEED_INVALID' | 'LOCK_REGISTRY_PRODUCT_DUPLICATE' | 'LOCK_REGISTRY_DOMAIN_DUPLICATE' | 'LOCK_REGISTRY_RANGE_INVALID' | 'LOCK_REGISTRY_RANGE_OVERLAP' | 'LOCK_REGISTRY_KEY_OUTSIDE_RANGE' | 'LOCK_REGISTRY_DOMAIN_UNKNOWN' | 'LOCK_KEY_SPACE_MISMATCH';
export declare class AdvisoryLockError extends DomainError<AdvisoryLockErrorCode> {
  constructor(code: AdvisoryLockErrorCode);
}
export declare const NAME_SEPARATOR = ":";
export declare const MAX_DOMAIN_BYTES = 32;
export declare const MAX_MEMBER_BYTES = 512;
export declare const REGISTRY_VERSION = 1;
export declare const SEED_HEX_LEN = 16;
export type KeySpace = 'bigint' | 'pair';
export interface RegisteredProduct {
  readonly name: string;
  /** Inclusive `key1` range this product may use for a legacy two-integer advisory lock. */
  readonly pairRange: readonly [number, number];
}
export interface RegisteredDomain {
  readonly name: string;
  readonly space: KeySpace;
  /** The allocated `key1` of a `pair` domain; null for a `bigint` domain. */
  readonly key1: number | null;
  readonly product: string;
}
export interface DomainRegistry {
  /** The one database-scoped seed. A caller never supplies it. */
  readonly seed: bigint;
  readonly products: readonly RegisteredProduct[];
  /** Registered domains sorted by name. */
  readonly domains: readonly RegisteredDomain[];
}
/** The exact name the database is asked to hash for one member of one domain. */
export declare function lockName(domain: string, member: string): string;
/** `hash_bytes_extended(k, keylen, seed)` from `src/backend/common/hash/hashfn.c`, unsigned. */
export declare function hashBytesExtended(bytes: Uint8Array, seed: bigint): bigint;
/** `hashtextextended(text, seed)`: the signed 64-bit advisory key PostgreSQL would use. */
export declare function hashtextExtended(text: string, seed: bigint): bigint;
/**
 * Reads the published key-space registry text. The refusals arrive in the same order as in the Rust
 * crate: layout version, then the seed, then each product, then each domain.
 */
export declare function loadRegistry(text: string): DomainRegistry;
/** The bigint key of a registered member, derived with the published seed. */
export declare function deriveKey(domain: string, member: string, registry: DomainRegistry): bigint;
/** The legacy two-integer key of a registered `pair` member: the allocated `key1` and the low 32 bits. */
export declare function pairKeyFor(domain: string, member: string, registry: DomainRegistry): {
  key1: number;
  key2: number;
};
/** The SQL that proves a derived key. */
export declare function sqlFor(domain: string, member: string, registry: DomainRegistry): string;
```

## dist/index.d.ts

```ts
import { DomainError } from "@ever-co/errors";
export type AdvisoryLockErrorCode = 'LOCK_DOMAIN_INVALID' | 'LOCK_MEMBER_INVALID' | 'LOCK_REGISTRY_VERSION_UNSUPPORTED' | 'LOCK_REGISTRY_SEED_INVALID' | 'LOCK_REGISTRY_PRODUCT_DUPLICATE' | 'LOCK_REGISTRY_DOMAIN_DUPLICATE' | 'LOCK_REGISTRY_RANGE_INVALID' | 'LOCK_REGISTRY_RANGE_OVERLAP' | 'LOCK_REGISTRY_KEY_OUTSIDE_RANGE' | 'LOCK_REGISTRY_DOMAIN_UNKNOWN' | 'LOCK_KEY_SPACE_MISMATCH';
export declare class AdvisoryLockError extends DomainError<AdvisoryLockErrorCode> {
  constructor(code: AdvisoryLockErrorCode);
}
export declare const NAME_SEPARATOR = ":";
export declare const MAX_DOMAIN_BYTES = 32;
export declare const MAX_MEMBER_BYTES = 512;
export declare const REGISTRY_VERSION = 1;
export declare const SEED_HEX_LEN = 16;
export type KeySpace = 'bigint' | 'pair';
export interface RegisteredProduct {
  readonly name: string;
  /** Inclusive `key1` range this product may use for a legacy two-integer advisory lock. */
  readonly pairRange: readonly [number, number];
}
export interface RegisteredDomain {
  readonly name: string;
  readonly space: KeySpace;
  /** The allocated `key1` of a `pair` domain; null for a `bigint` domain. */
  readonly key1: number | null;
  readonly product: string;
}
export interface DomainRegistry {
  /** The one database-scoped seed. A caller never supplies it. */
  readonly seed: bigint;
  readonly products: readonly RegisteredProduct[];
  /** Registered domains sorted by name. */
  readonly domains: readonly RegisteredDomain[];
}
/** The exact name the database is asked to hash for one member of one domain. */
export declare function lockName(domain: string, member: string): string;
/** `hash_bytes_extended(k, keylen, seed)` from `src/backend/common/hash/hashfn.c`, unsigned. */
export declare function hashBytesExtended(bytes: Uint8Array, seed: bigint): bigint;
/** `hashtextextended(text, seed)`: the signed 64-bit advisory key PostgreSQL would use. */
export declare function hashtextExtended(text: string, seed: bigint): bigint;
/**
 * Reads the published key-space registry text. The refusals arrive in the same order as in the Rust
 * crate: layout version, then the seed, then each product, then each domain.
 */
export declare function loadRegistry(text: string): DomainRegistry;
/** The bigint key of a registered member, derived with the published seed. */
export declare function deriveKey(domain: string, member: string, registry: DomainRegistry): bigint;
/** The legacy two-integer key of a registered `pair` member: the allocated `key1` and the low 32 bits. */
export declare function pairKeyFor(domain: string, member: string, registry: DomainRegistry): {
  key1: number;
  key2: number;
};
/** The SQL that proves a derived key. */
export declare function sqlFor(domain: string, member: string, registry: DomainRegistry): string;
```
