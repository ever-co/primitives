# API report

## dist/index.d.cts

```ts
type PackageCode = 'package_unsafe' | 'path_too_long' | 'not_ascii';
type PackageReason =
/** The path starts at the root of a disk. */
'path_absolute' |
/** The path has a `..` segment. */
'path_outside' |
/** The path is not written in a way that every system reads alike. */
'path_form' |
/** A segment is the name of a device on some system. */
'path_reserved' |
/** The path is there twice, also in other letter case or Unicode form, or is a folder of another path. */
'path_twice' |
/** The entry is a link, a folder, a device or an extension. */
'not_a_file' |
/** There are more or fewer bytes or entries than stated. */
'not_as_stated' |
/** The archive is not written in its one form. */
'archive_form' | 'path_too_long' | 'not_ascii';
interface PackageIssue {
  readonly code: PackageCode;
  readonly reason: PackageReason;
  /** Empty when the issue belongs to no single path. */
  readonly path: string;
}
interface PackageFile {
  readonly path: string;
  readonly bytes: Uint8Array;
}
interface ArchiveRules {
  /** The archive holds code, so every file except a WebAssembly module must be ASCII. */
  readonly code?: boolean;
}
/** What the signed head of a package says about an archive. */
interface ArchiveFacts {
  readonly files: number;
  readonly bytes: number;
}
type ArchiveWritten = {
  readonly ok: true;
  readonly archive: Uint8Array;
} | {
  readonly ok: false;
  readonly issues: readonly PackageIssue[];
};
type ArchiveRead = {
  readonly ok: true;
  readonly files: readonly PackageFile[];
} | {
  readonly ok: false;
  readonly issue: PackageIssue;
};
/** Write files as one archive. The same files give the same bytes in any order and on any system. */
export declare function writeArchive(files: readonly PackageFile[], rules?: ArchiveRules): ArchiveWritten;
/**
 * Read an archive that nobody has checked yet. It is refused unless it is exactly what `writeArchive` would have
 * written and what the head of the package states. The files share their memory with the archive.
 */
export declare function readArchive(archive: Uint8Array, stated: ArchiveFacts, rules?: ArchiveRules): ArchiveRead;
type Json = null | boolean | number | string | readonly Json[] | {
  readonly [key: string]: Json;
};
/**
 * Write JSON in its one form: keys in the order of their UTF-16 code units, no spare space, UTF-8.
 * Null means that the value has no such form, for example a number that is not exact everywhere.
 * An object member that is undefined is left out.
 */
export declare function writeSortedJson(value: unknown): Uint8Array | null;
/** Read JSON only if it is written in its one form. Undefined stands for any other content. */
export declare function readSortedJson(bytes: Uint8Array): Json | undefined;
export type { ArchiveFacts, ArchiveRead, ArchiveRules, ArchiveWritten, Json, PackageCode, PackageFile, PackageIssue, PackageReason };
```

## dist/index.d.ts

```ts
type PackageCode = 'package_unsafe' | 'path_too_long' | 'not_ascii';
type PackageReason =
/** The path starts at the root of a disk. */
'path_absolute' |
/** The path has a `..` segment. */
'path_outside' |
/** The path is not written in a way that every system reads alike. */
'path_form' |
/** A segment is the name of a device on some system. */
'path_reserved' |
/** The path is there twice, also in other letter case or Unicode form, or is a folder of another path. */
'path_twice' |
/** The entry is a link, a folder, a device or an extension. */
'not_a_file' |
/** There are more or fewer bytes or entries than stated. */
'not_as_stated' |
/** The archive is not written in its one form. */
'archive_form' | 'path_too_long' | 'not_ascii';
interface PackageIssue {
  readonly code: PackageCode;
  readonly reason: PackageReason;
  /** Empty when the issue belongs to no single path. */
  readonly path: string;
}
interface PackageFile {
  readonly path: string;
  readonly bytes: Uint8Array;
}
interface ArchiveRules {
  /** The archive holds code, so every file except a WebAssembly module must be ASCII. */
  readonly code?: boolean;
}
/** What the signed head of a package says about an archive. */
interface ArchiveFacts {
  readonly files: number;
  readonly bytes: number;
}
type ArchiveWritten = {
  readonly ok: true;
  readonly archive: Uint8Array;
} | {
  readonly ok: false;
  readonly issues: readonly PackageIssue[];
};
type ArchiveRead = {
  readonly ok: true;
  readonly files: readonly PackageFile[];
} | {
  readonly ok: false;
  readonly issue: PackageIssue;
};
/** Write files as one archive. The same files give the same bytes in any order and on any system. */
export declare function writeArchive(files: readonly PackageFile[], rules?: ArchiveRules): ArchiveWritten;
/**
 * Read an archive that nobody has checked yet. It is refused unless it is exactly what `writeArchive` would have
 * written and what the head of the package states. The files share their memory with the archive.
 */
export declare function readArchive(archive: Uint8Array, stated: ArchiveFacts, rules?: ArchiveRules): ArchiveRead;
type Json = null | boolean | number | string | readonly Json[] | {
  readonly [key: string]: Json;
};
/**
 * Write JSON in its one form: keys in the order of their UTF-16 code units, no spare space, UTF-8.
 * Null means that the value has no such form, for example a number that is not exact everywhere.
 * An object member that is undefined is left out.
 */
export declare function writeSortedJson(value: unknown): Uint8Array | null;
/** Read JSON only if it is written in its one form. Undefined stands for any other content. */
export declare function readSortedJson(bytes: Uint8Array): Json | undefined;
export type { ArchiveFacts, ArchiveRead, ArchiveRules, ArchiveWritten, Json, PackageCode, PackageFile, PackageIssue, PackageReason };
```
