# API report

## dist/index.d.cts

```ts
type PackageCode = 'package_unsafe' | 'path_too_long' | 'not_ascii' | 'migration_mark';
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
'archive_form' |
/** A JSON part is not in its one form or has other fields than it must have. */
'json_form' |
/** A value of the configuration is not allowed. */
'value_form' |
/** Something is not there that the form of the app needs or that the configuration names. */
'part_missing' |
/** The form of the app cannot have this part. */
'part_forbidden' |
/** The path of a migration does not start with the name of a database. */
'migration_path' |
/** A migration says something else about itself than the configuration, or not in its first line. */
'migration_mark' |
/** The packages of one index belong to different apps or versions. */
'not_one_app' |
/** An index has two packages of one form. */
'form_twice' | 'path_too_long' | 'not_ascii';
interface PackageIssue {
  readonly code: PackageCode;
  readonly reason: PackageReason;
  /** A path, a part of the package or a field of its configuration. Empty when the issue belongs to a whole archive. */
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
type PackageForm = 'container' | 'static' | 'worker';
/** `contract` takes something away that the release before may still use. `expand` does not. */
type MigrationPhase = 'contract' | 'expand';
/** How a value has to be written where its mark stands. */
type MarkContext = 'html' | 'json' | 'plain' | 'script';
interface PackageBuild {
  readonly strategy: string;
  readonly adapter?: string | undefined;
  /** The same source gives the same package. */
  readonly repeatable: boolean;
  /** Findings that a person has looked at, sorted by digest. */
  readonly cleared?: readonly {
    readonly digest: string;
    readonly reason: string;
  }[] | undefined;
}
/** A file that holds the place of a value which differs per installation. */
interface PackageMark {
  readonly name: string;
  /** `worker/` or `assets/` and the path in that archive. */
  readonly file: string;
  readonly context: MarkContext;
}
interface AssetFacts {
  readonly path: string;
  readonly size: number;
  readonly digest: string;
  readonly type: string;
}
interface MigrationFacts {
  readonly path: string;
  readonly size: number;
  readonly digest: string;
  readonly phase: MigrationPhase;
}
/** The configuration of a package. Its digest covers everything else. */
interface PackageConfig {
  readonly name: string;
  readonly version: string;
  readonly form: PackageForm;
  /** Digest of the document that describes the app. */
  readonly spec: string;
  readonly commit?: string | undefined;
  readonly build: PackageBuild;
  readonly marks?: readonly PackageMark[] | undefined;
  readonly worker?: ArchiveFacts | undefined;
  readonly assets?: {
    readonly bytes: number;
    readonly files: readonly AssetFacts[];
  } | undefined;
  readonly migrations?: {
    readonly bytes: number;
    readonly files: readonly MigrationFacts[];
  } | undefined;
  /** Digest of the container image. */
  readonly image?: string | undefined;
}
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
type PartName = 'assets' | 'config' | 'migrations' | 'spec' | 'tools' | 'worker';
/** One stored part of a package, as a registry names it. */
interface PackagePart {
  readonly part: PartName;
  readonly mediaType: string;
  readonly digest: string;
  readonly size: number;
}
type ManifestRead = {
  readonly ok: true;
  readonly parts: readonly PackagePart[];
} | {
  readonly ok: false;
  readonly issue: PackageIssue;
};
interface IndexEntry {
  readonly form: PackageForm;
  readonly digest: string;
  readonly size: number;
}
/** What names one package: the digest and size of its manifest, and its configuration. */
interface PackageHead {
  readonly digest: string;
  readonly size: number;
  readonly config: PackageConfig;
}
type IndexWritten = {
  readonly ok: true;
  readonly digest: string;
  readonly index: Uint8Array;
} | {
  readonly ok: false;
  readonly issues: readonly PackageIssue[];
};
type IndexRead = {
  readonly ok: true;
  readonly packages: readonly IndexEntry[];
} | {
  readonly ok: false;
  readonly issue: PackageIssue;
};
/** The media types of all parts, in the order of the manifest. */
export declare const mediaTypes: Readonly<Record<PartName, string>>;
/** Check a manifest against its digest and list the parts to fetch, the configuration first. */
export declare function readManifest(digest: string, manifest: Uint8Array): Promise<ManifestRead>;
/** Bind the packages of one app that were built in several forms, in the order of preference. */
export declare function writeIndex(packages: readonly PackageHead[]): Promise<IndexWritten>;
/** Check an index against its digest and list its packages. */
export declare function readIndex(digest: string, index: Uint8Array): Promise<IndexRead>;
/** A migration. Its path starts with the name of the database that it belongs to. */
interface MigrationFile extends PackageFile {
  /** Name a file `contract` that cannot say so in its first line. */
  readonly phase?: MigrationPhase | undefined;
}
interface PackageInput {
  readonly name: string;
  readonly version: string;
  readonly form: PackageForm;
  readonly commit?: string | undefined;
  readonly build: PackageBuild;
  readonly marks?: readonly PackageMark[] | undefined;
  /** The document that describes the app, byte for byte. */
  readonly spec: Uint8Array;
  readonly worker?: readonly PackageFile[] | undefined;
  readonly assets?: readonly PackageFile[] | undefined;
  readonly migrations?: readonly MigrationFile[] | undefined;
  readonly tools?: Json | undefined;
  /** Digest of the container image. */
  readonly image?: string | undefined;
}
type PackageWritten = (PackageHead & {
  readonly ok: true;
  readonly manifest: Uint8Array;
  readonly blobs: ReadonlyMap<string, Uint8Array>;
}) | {
  readonly ok: false;
  readonly issues: readonly PackageIssue[];
};
/** A package whose every byte was checked. */
interface PackageContent extends PackageHead {
  readonly ok: true;
  readonly spec: Uint8Array;
  readonly worker: readonly PackageFile[];
  readonly assets: readonly PackageFile[];
  readonly migrations: readonly PackageFile[];
  readonly tools?: Json;
}
type PackageRead = PackageContent | {
  readonly ok: false;
  readonly issue: PackageIssue;
};
/**
 * Write a package: its parts as blobs, the configuration that describes them and the manifest that names them all.
 * The digest of the manifest is the name of the package. The same input gives the same digest in any order of the files.
 */
export declare function writePackage(input: PackageInput): Promise<PackageWritten>;
/**
 * Read a package that nobody has checked yet. Start with the digest that was signed or written down, fetch the parts that
 * `readManifest` lists, and pass them by their digest. Nothing is accepted that differs from what the digest covers.
 */
export declare function readPackage(digest: string, manifest: Uint8Array, blobs: ReadonlyMap<string, Uint8Array>): Promise<PackageRead>;
/** Name the media type of a static file by the ending of its path. An unknown ending gives plain bytes. */
export declare function mediaTypeOf(path: string): string;
export type { ArchiveFacts, ArchiveRead, ArchiveRules, ArchiveWritten, AssetFacts, IndexEntry, IndexRead, IndexWritten, Json, ManifestRead, MarkContext, MigrationFacts, MigrationFile, MigrationPhase, PackageBuild, PackageCode, PackageConfig, PackageContent, PackageFile, PackageForm, PackageHead, PackageInput, PackageIssue, PackageMark, PackagePart, PackageRead, PackageReason, PackageWritten, PartName };
```

## dist/index.d.ts

```ts
type PackageCode = 'package_unsafe' | 'path_too_long' | 'not_ascii' | 'migration_mark';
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
'archive_form' |
/** A JSON part is not in its one form or has other fields than it must have. */
'json_form' |
/** A value of the configuration is not allowed. */
'value_form' |
/** Something is not there that the form of the app needs or that the configuration names. */
'part_missing' |
/** The form of the app cannot have this part. */
'part_forbidden' |
/** The path of a migration does not start with the name of a database. */
'migration_path' |
/** A migration says something else about itself than the configuration, or not in its first line. */
'migration_mark' |
/** The packages of one index belong to different apps or versions. */
'not_one_app' |
/** An index has two packages of one form. */
'form_twice' | 'path_too_long' | 'not_ascii';
interface PackageIssue {
  readonly code: PackageCode;
  readonly reason: PackageReason;
  /** A path, a part of the package or a field of its configuration. Empty when the issue belongs to a whole archive. */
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
type PackageForm = 'container' | 'static' | 'worker';
/** `contract` takes something away that the release before may still use. `expand` does not. */
type MigrationPhase = 'contract' | 'expand';
/** How a value has to be written where its mark stands. */
type MarkContext = 'html' | 'json' | 'plain' | 'script';
interface PackageBuild {
  readonly strategy: string;
  readonly adapter?: string | undefined;
  /** The same source gives the same package. */
  readonly repeatable: boolean;
  /** Findings that a person has looked at, sorted by digest. */
  readonly cleared?: readonly {
    readonly digest: string;
    readonly reason: string;
  }[] | undefined;
}
/** A file that holds the place of a value which differs per installation. */
interface PackageMark {
  readonly name: string;
  /** `worker/` or `assets/` and the path in that archive. */
  readonly file: string;
  readonly context: MarkContext;
}
interface AssetFacts {
  readonly path: string;
  readonly size: number;
  readonly digest: string;
  readonly type: string;
}
interface MigrationFacts {
  readonly path: string;
  readonly size: number;
  readonly digest: string;
  readonly phase: MigrationPhase;
}
/** The configuration of a package. Its digest covers everything else. */
interface PackageConfig {
  readonly name: string;
  readonly version: string;
  readonly form: PackageForm;
  /** Digest of the document that describes the app. */
  readonly spec: string;
  readonly commit?: string | undefined;
  readonly build: PackageBuild;
  readonly marks?: readonly PackageMark[] | undefined;
  readonly worker?: ArchiveFacts | undefined;
  readonly assets?: {
    readonly bytes: number;
    readonly files: readonly AssetFacts[];
  } | undefined;
  readonly migrations?: {
    readonly bytes: number;
    readonly files: readonly MigrationFacts[];
  } | undefined;
  /** Digest of the container image. */
  readonly image?: string | undefined;
}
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
type PartName = 'assets' | 'config' | 'migrations' | 'spec' | 'tools' | 'worker';
/** One stored part of a package, as a registry names it. */
interface PackagePart {
  readonly part: PartName;
  readonly mediaType: string;
  readonly digest: string;
  readonly size: number;
}
type ManifestRead = {
  readonly ok: true;
  readonly parts: readonly PackagePart[];
} | {
  readonly ok: false;
  readonly issue: PackageIssue;
};
interface IndexEntry {
  readonly form: PackageForm;
  readonly digest: string;
  readonly size: number;
}
/** What names one package: the digest and size of its manifest, and its configuration. */
interface PackageHead {
  readonly digest: string;
  readonly size: number;
  readonly config: PackageConfig;
}
type IndexWritten = {
  readonly ok: true;
  readonly digest: string;
  readonly index: Uint8Array;
} | {
  readonly ok: false;
  readonly issues: readonly PackageIssue[];
};
type IndexRead = {
  readonly ok: true;
  readonly packages: readonly IndexEntry[];
} | {
  readonly ok: false;
  readonly issue: PackageIssue;
};
/** The media types of all parts, in the order of the manifest. */
export declare const mediaTypes: Readonly<Record<PartName, string>>;
/** Check a manifest against its digest and list the parts to fetch, the configuration first. */
export declare function readManifest(digest: string, manifest: Uint8Array): Promise<ManifestRead>;
/** Bind the packages of one app that were built in several forms, in the order of preference. */
export declare function writeIndex(packages: readonly PackageHead[]): Promise<IndexWritten>;
/** Check an index against its digest and list its packages. */
export declare function readIndex(digest: string, index: Uint8Array): Promise<IndexRead>;
/** A migration. Its path starts with the name of the database that it belongs to. */
interface MigrationFile extends PackageFile {
  /** Name a file `contract` that cannot say so in its first line. */
  readonly phase?: MigrationPhase | undefined;
}
interface PackageInput {
  readonly name: string;
  readonly version: string;
  readonly form: PackageForm;
  readonly commit?: string | undefined;
  readonly build: PackageBuild;
  readonly marks?: readonly PackageMark[] | undefined;
  /** The document that describes the app, byte for byte. */
  readonly spec: Uint8Array;
  readonly worker?: readonly PackageFile[] | undefined;
  readonly assets?: readonly PackageFile[] | undefined;
  readonly migrations?: readonly MigrationFile[] | undefined;
  readonly tools?: Json | undefined;
  /** Digest of the container image. */
  readonly image?: string | undefined;
}
type PackageWritten = (PackageHead & {
  readonly ok: true;
  readonly manifest: Uint8Array;
  readonly blobs: ReadonlyMap<string, Uint8Array>;
}) | {
  readonly ok: false;
  readonly issues: readonly PackageIssue[];
};
/** A package whose every byte was checked. */
interface PackageContent extends PackageHead {
  readonly ok: true;
  readonly spec: Uint8Array;
  readonly worker: readonly PackageFile[];
  readonly assets: readonly PackageFile[];
  readonly migrations: readonly PackageFile[];
  readonly tools?: Json;
}
type PackageRead = PackageContent | {
  readonly ok: false;
  readonly issue: PackageIssue;
};
/**
 * Write a package: its parts as blobs, the configuration that describes them and the manifest that names them all.
 * The digest of the manifest is the name of the package. The same input gives the same digest in any order of the files.
 */
export declare function writePackage(input: PackageInput): Promise<PackageWritten>;
/**
 * Read a package that nobody has checked yet. Start with the digest that was signed or written down, fetch the parts that
 * `readManifest` lists, and pass them by their digest. Nothing is accepted that differs from what the digest covers.
 */
export declare function readPackage(digest: string, manifest: Uint8Array, blobs: ReadonlyMap<string, Uint8Array>): Promise<PackageRead>;
/** Name the media type of a static file by the ending of its path. An unknown ending gives plain bytes. */
export declare function mediaTypeOf(path: string): string;
export type { ArchiveFacts, ArchiveRead, ArchiveRules, ArchiveWritten, AssetFacts, IndexEntry, IndexRead, IndexWritten, Json, ManifestRead, MarkContext, MigrationFacts, MigrationFile, MigrationPhase, PackageBuild, PackageCode, PackageConfig, PackageContent, PackageFile, PackageForm, PackageHead, PackageInput, PackageIssue, PackageMark, PackagePart, PackageRead, PackageReason, PackageWritten, PartName };
```
