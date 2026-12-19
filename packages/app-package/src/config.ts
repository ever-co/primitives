// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import type { ArchiveFacts } from './archive.js';

export type PackageForm = 'container' | 'static' | 'worker';
/** `contract` takes something away that the release before may still use. `expand` does not. */
export type MigrationPhase = 'contract' | 'expand';
/** How a value has to be written where its mark stands. */
export type MarkContext = 'html' | 'json' | 'plain' | 'script';

export interface PackageBuild {
  readonly strategy: string;
  readonly adapter?: string | undefined;
  /** The same source gives the same package. */
  readonly repeatable: boolean;
  /** Findings that a person has looked at, sorted by digest. */
  readonly cleared?: readonly { readonly digest: string; readonly reason: string }[] | undefined;
}

/** A file that holds the place of a value which differs per installation. */
export interface PackageMark {
  readonly name: string;
  /** `worker/` or `assets/` and the path in that archive. */
  readonly file: string;
  readonly context: MarkContext;
}

export interface AssetFacts {
  readonly path: string;
  readonly size: number;
  readonly digest: string;
  readonly type: string;
}

export interface MigrationFacts {
  readonly path: string;
  readonly size: number;
  readonly digest: string;
  readonly phase: MigrationPhase;
}

/** The configuration of a package. Its digest covers everything else. */
export interface PackageConfig {
  readonly name: string;
  readonly version: string;
  readonly form: PackageForm;
  /** Digest of the document that describes the app. */
  readonly spec: string;
  readonly commit?: string | undefined;
  readonly build: PackageBuild;
  readonly marks?: readonly PackageMark[] | undefined;
  readonly worker?: ArchiveFacts | undefined;
  readonly assets?: { readonly bytes: number; readonly files: readonly AssetFacts[] } | undefined;
  readonly migrations?: { readonly bytes: number; readonly files: readonly MigrationFacts[] } | undefined;
  /** Digest of the container image. */
  readonly image?: string | undefined;
}

type Check = (value: unknown) => boolean;
type Fields = Readonly<Record<string, Check>>;

export const record = (needed: Fields, optional: Fields = {}): Check => value => {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) return false;
  return Object.keys(needed).every(key => Object.hasOwn(value, key)) && Object.entries(value).every(([key, item]) => {
    if (Object.hasOwn(needed, key)) return needed[key]!(item);
    return Object.hasOwn(optional, key) && optional[key]!(item);
  });
};

export const isDigest = (value: string): boolean => /^sha256:[0-9a-f]{64}$/.test(value);
