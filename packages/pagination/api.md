# API report

## dist/index.d.cts

```ts
export declare const CURSOR_MAX_LENGTH = 512;
export declare const KEYSET_DEFAULT_LIMIT = 200;
export declare const KEYSET_MAX_LIMIT = 500;
export interface SortKey {
  readonly field: string;
  readonly direction: 'ASC' | 'DESC';
}
export interface CursorPayload {
  readonly sortValue: string;
  readonly id: string;
  readonly fingerprint?: string;
}
export interface KeysetPosition {
  /** Database timestamp text. Retain the original fractional precision. */
  readonly updatedAt: string;
  readonly id: string;
}
/** Opaque row positions. A fingerprint detects a changed order and does not authenticate a caller. */
export declare class CursorCodec {
  static encode(sortValue: unknown, id: unknown, sort?: readonly SortKey[]): string;
  static decode(cursor: unknown): CursorPayload;
  static decodeForSort(cursor: unknown, sort: readonly SortKey[]): CursorPayload;
  static fingerprint(sort: readonly SortKey[] | undefined): string;
}
export declare function encodeKeysetCursor(position: KeysetPosition): string;
export declare function decodeKeysetCursor(token: unknown): KeysetPosition;
export declare function keysetLimit(limit: number | null | undefined): number;
```

## dist/index.d.ts

```ts
export declare const CURSOR_MAX_LENGTH = 512;
export declare const KEYSET_DEFAULT_LIMIT = 200;
export declare const KEYSET_MAX_LIMIT = 500;
export interface SortKey {
  readonly field: string;
  readonly direction: 'ASC' | 'DESC';
}
export interface CursorPayload {
  readonly sortValue: string;
  readonly id: string;
  readonly fingerprint?: string;
}
export interface KeysetPosition {
  /** Database timestamp text. Retain the original fractional precision. */
  readonly updatedAt: string;
  readonly id: string;
}
/** Opaque row positions. A fingerprint detects a changed order and does not authenticate a caller. */
export declare class CursorCodec {
  static encode(sortValue: unknown, id: unknown, sort?: readonly SortKey[]): string;
  static decode(cursor: unknown): CursorPayload;
  static decodeForSort(cursor: unknown, sort: readonly SortKey[]): CursorPayload;
  static fingerprint(sort: readonly SortKey[] | undefined): string;
}
export declare function encodeKeysetCursor(position: KeysetPosition): string;
export declare function decodeKeysetCursor(token: unknown): KeysetPosition;
export declare function keysetLimit(limit: number | null | undefined): number;
```
