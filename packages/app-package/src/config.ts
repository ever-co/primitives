// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import type { ArchiveFacts } from './archive.js';
import { readSortedJson } from './json.js';
import { issue, type PackageIssue } from './paths.js';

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

const text: Check = value => typeof value === 'string';
const flag: Check = value => typeof value === 'boolean';
const count: Check = value => Number.isSafeInteger(value) && (value as number) >= 0;
const oneOf = (...names: string[]): Check => value => names.includes(value as string);
const list = (item: Check): Check => value => Array.isArray(value) && value.every(item);

export const record = (needed: Fields, optional: Fields = {}): Check => value => {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) return false;
  return Object.keys(needed).every(key => Object.hasOwn(value, key)) && Object.entries(value).every(([key, item]) => {
    if (Object.hasOwn(needed, key)) return needed[key]!(item);
    return Object.hasOwn(optional, key) && optional[key]!(item);
  });
};

const file = { path: text, size: count, digest: text };
const isConfig = record({
  name: text,
  version: text,
  form: oneOf('container', 'static', 'worker'),
  spec: text,
  build: record({ strategy: text, repeatable: flag }, {
    adapter: text, cleared: list(record({ digest: text, reason: text })),
  }),
}, {
  commit: text,
  marks: list(record({ name: text, file: text, context: oneOf('html', 'json', 'plain', 'script') })),
  worker: record({ files: count, bytes: count }),
  assets: record({ bytes: count, files: list(record({ ...file, type: text })) }),
  migrations: record({ bytes: count, files: list(record({ ...file, phase: oneOf('contract', 'expand') })) }),
  image: text,
});

/** Read a configuration only if it has its one form and no field that this version does not know. */
export function readConfig(bytes: Uint8Array): PackageConfig | null {
  const value: unknown = readSortedJson(bytes);
  return isConfig(value) ? value as PackageConfig : null;
}

export const isDigest = (value: string): boolean => /^sha256:[0-9a-f]{64}$/.test(value);
const isName = (value: string) => /^[a-z](?:[-a-z0-9]{0,30}[a-z0-9])?$/.test(value);
const isType = (value: string) =>
  value.length <= 127 && /^[a-z0-9][a-z0-9.+-]*\/[a-z0-9][a-z0-9.+-]*(?:; charset=utf-8)?$/.test(value);

/** Every entry must be there once and stand behind the one before it. */
function sorted(keys: readonly string[]): boolean {
  return keys.every((key, index) => index === 0 || keys[index - 1]! < key);
}

function isBuild({ strategy, adapter, cleared }: PackageBuild): boolean {
  return /^[a-z][a-z0-9-]{0,63}$/.test(strategy) &&
    (adapter === undefined || /^[a-z0-9@][a-z0-9@._/-]{0,127}$/.test(adapter)) &&
    (cleared === undefined || cleared.length > 0 && sorted(cleared.map(({ digest }) => digest)) &&
      cleared.every(({ digest, reason }) => isDigest(digest) && /^\P{Cc}{1,500}$/u.test(reason)));
}

const parts = {
  container: { needed: ['image'], foreign: ['assets', 'worker'] },
  static: { needed: ['assets'], foreign: ['image', 'worker'] },
  worker: { needed: ['worker'], foreign: ['image'] },
} as const;

/** Check the values of a configuration that has the right fields. */
export function configIssues(config: PackageConfig): PackageIssue[] {
  const { name, version, form, spec, commit, build, marks, worker, assets, migrations, image } = config;
  const allowed = {
    assets: !assets || assets.files.length > 0 && assets.files.every(({ type }) => isType(type)),
    build: isBuild(build),
    commit: commit === undefined || /^(?:[0-9a-f]{40}|[0-9a-f]{64})$/.test(commit),
    image: image === undefined || isDigest(image),
    marks: !marks || marks.length > 0 && marks.every(mark => /^[A-Z][A-Z0-9_]{0,127}$/.test(mark.name)) &&
      // A space sorts before every character of a name.
      sorted(marks.map(mark => mark.name + ' ' + mark.file)),
    migrations: !migrations || migrations.files.length > 0,
    name: isName(name),
    spec: isDigest(spec),
    version: /^[0-9A-Za-z][0-9A-Za-z._+-]{0,127}$/.test(version),
    worker: !worker || worker.files > 0,
  };
  const { needed, foreign } = parts[form];
  return [
    ...Object.entries(allowed).filter(([, fine]) => !fine).map(([key]) => issue('value_form', key)),
    ...needed.filter(part => config[part] === undefined).map(part => issue('part_missing', part)),
    ...foreign.filter(part => config[part] !== undefined).map(part => issue('part_forbidden', part)),
    ...(migrations?.files ?? []).filter(({ path }) => !/^[^/]+\/./s.test(path) || !isName(path.split('/')[0]!))
      .map(({ path }) => issue('migration_path', 'migrations/' + path)),
  ];
}
