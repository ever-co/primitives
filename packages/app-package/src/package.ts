// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { readArchive, writeArchive, type PackageFile } from './archive.js';
import {
  configIssues, readConfig, type MigrationPhase, type PackageBuild, type PackageConfig, type PackageForm, type PackageMark,
} from './config.js';
import { readSortedJson, writeSortedJson, type Json } from './json.js';
import {
  digestOf, mediaTypes, readManifest, writeManifest, type PackageHead, type PackagePart, type PartName,
} from './manifest.js';
import { issue, type PackageIssue } from './paths.js';
import { mediaTypeOf } from './types.js';

/** A migration. Its path starts with the name of the database that it belongs to. */
export interface MigrationFile extends PackageFile {
  /** Name a file `contract` that cannot say so in its first line. */
  readonly phase?: MigrationPhase | undefined;
}

export interface PackageInput {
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

export type PackageWritten =
  | (PackageHead & { readonly ok: true; readonly manifest: Uint8Array; readonly blobs: ReadonlyMap<string, Uint8Array> })
  | { readonly ok: false; readonly issues: readonly PackageIssue[] };

/** A package whose every byte was checked. */
export interface PackageContent extends PackageHead {
  readonly ok: true;
  readonly spec: Uint8Array;
  readonly worker: readonly PackageFile[];
  readonly assets: readonly PackageFile[];
  readonly migrations: readonly PackageFile[];
  readonly tools?: Json;
}

export type PackageRead = PackageContent | { readonly ok: false; readonly issue: PackageIssue };

type ArchiveName = 'assets' | 'migrations' | 'worker';
const maxSpec = 256 * 1024;

const inside = (part: PartName, { reason, path }: PackageIssue) => issue(reason, path ? part + '/' + path : part);

function isSpec(bytes: Uint8Array): boolean {
  try {
    new TextDecoder('utf-8', { fatal: true }).decode(bytes);
    return bytes.length > 0 && bytes.length <= maxSpec;
  } catch {
    return false;
  }
}

/**
 * Find the line `-- ever: contract`. It counts only as the first line, in this letter case and without a blank before
 * the colon, so anything else that starts like it is a mistake.
 */
function statedPhase({ bytes }: PackageFile): MigrationPhase | 'mistaken' | null {
  const start = bytes[0] === 0xef && bytes[1] === 0xbb && bytes[2] === 0xbf ? 3 : 0;
  const lines = new TextDecoder('latin1').decode(bytes.subarray(start)).split('\n');
  const at = lines.findIndex(line => /^[ \t]*--[ \t]*ever[ \t]*:/i.test(line));
  if (at < 0) return null;
  const word = /^[ \t]*--[ \t]*ever:[ \t]*(contract|expand)[ \t\r]*$/.exec(lines[at]!)?.[1];
  return at === 0 && word ? word as MigrationPhase : 'mistaken';
}

/** Check what the configuration says about the content of files. */
function contentIssues(config: PackageConfig, files: Readonly<Record<ArchiveName, readonly PackageFile[]>>): PackageIssue[] {
  const phases = new Map(config.migrations?.files.map(({ path, phase }) => [path, phase]));
  const known = new Set((['assets', 'worker'] as const).flatMap(part => files[part].map(({ path }) => part + '/' + path)));
  return [
    ...files.migrations.filter(file => {
      const stated = statedPhase(file);
      return stated === 'mistaken' || stated === 'contract' && phases.get(file.path) !== stated;
    }).map(({ path }) => issue('migration_mark', 'migrations/' + path)),
    ...(config.marks ?? []).filter(({ file }) => !known.has(file)).map(({ file }) => issue('part_missing', file)),
  ];
}

const listed = <T>(items: readonly T[] | undefined): readonly T[] | undefined => items?.length ? items : undefined;

/**
 * Write a package: its parts as blobs, the configuration that describes them and the manifest that names them all.
 * The digest of the manifest is the name of the package. The same input gives the same digest in any order of the files.
 */
export async function writePackage(input: PackageInput): Promise<PackageWritten> {
  const { name, version, form, commit, build, marks, spec, worker = [], assets = [], migrations = [], tools, image } = input;
  const issues: PackageIssue[] = isSpec(spec) ? [] : [issue('value_form', 'spec')];
  const stored = new Map<PartName, Uint8Array>([['spec', spec]]);
  const files = { worker, assets, migrations };
  const read: Record<ArchiveName, readonly PackageFile[]> = { worker: [], assets: [], migrations: [] };
  for (const part of ['worker', 'assets', 'migrations'] as const) {
    if (!files[part].length) continue;
    const written = writeArchive(files[part], { code: part === 'worker' });
    if (written.ok) {
      const { archive } = written;
      const back = readArchive(archive, { files: files[part].length, bytes: archive.length });
      if (back.ok) read[part] = back.files;
      else issues.push(inside(part, back.issue));
      stored.set(part, archive);
    } else {
      issues.push(...written.issues.map(found => inside(part, found)));
    }
  }
  if (tools !== undefined) {
    const bytes = writeSortedJson(tools);
    if (bytes) stored.set('tools', bytes);
    else issues.push(issue('json_form', 'tools'));
  }
  if (issues.length) return Object.freeze({ ok: false, issues: Object.freeze(issues) });

  const given = new Map(migrations.map(file => [file.path, file.phase]));
  const facts = async ({ path, bytes }: PackageFile) => ({ path, size: bytes.length, digest: await digestOf(bytes) });
  const bytesOf = (part: ArchiveName) => stored.get(part)!.length;
  const config: PackageConfig = {
    name, version, form, commit, image, spec: await digestOf(spec),
    build: {
      ...build,
      cleared: listed(build.cleared?.toSorted((a, b) => a.digest < b.digest ? -1 : 1)),
    },
    marks: listed(marks?.toSorted((a, b) => a.name + ' ' + a.file < b.name + ' ' + b.file ? -1 : 1)),
    worker: read.worker.length ? { files: read.worker.length, bytes: bytesOf('worker') } : undefined,
    assets: read.assets.length ? {
      bytes: bytesOf('assets'),
      files: await Promise.all(read.assets.map(async file => ({ ...await facts(file), type: mediaTypeOf(file.path) }))),
    } : undefined,
    migrations: read.migrations.length ? {
      bytes: bytesOf('migrations'),
      files: await Promise.all(read.migrations.map(async file => {
        const contract = given.get(file.path) === 'contract' || statedPhase(file) === 'contract';
        return { ...await facts(file), phase: contract ? 'contract' as const : 'expand' as const };
      })),
    } : undefined,
  };
  issues.push(...configIssues(config), ...contentIssues(config, read));
  const bytes = writeSortedJson(config);
  if (!bytes && !issues.length) issues.push(issue('json_form', 'config'));
  if (issues.length) return Object.freeze({ ok: false, issues: Object.freeze(issues) });

  stored.set('config', bytes!);
  const parts: PackagePart[] = [];
  for (const [part, mediaType] of Object.entries(mediaTypes) as [PartName, string][]) {
    const blob = stored.get(part);
    if (blob) parts.push({ part, mediaType, digest: await digestOf(blob), size: blob.length });
  }
  const manifest = writeManifest(parts);
  const blobs = new Map(parts.map(({ part, digest }) => [digest, stored.get(part)!]));
  return Object.freeze({
    ok: true, digest: await digestOf(manifest), size: manifest.length, config: readConfig(bytes!)!, manifest, blobs,
  });
}

/**
 * Read a package that nobody has checked yet. Start with the digest that was signed or written down, fetch the parts that
 * `readManifest` lists, and pass them by their digest. Nothing is accepted that differs from what the digest covers.
 */
export async function readPackage(
  digest: string, manifest: Uint8Array, blobs: ReadonlyMap<string, Uint8Array>,
): Promise<PackageRead> {
  const refuse = (found: PackageIssue) => Object.freeze({ ok: false, issue: found } as const);
  const head = await readManifest(digest, manifest);
  if (!head.ok) return head;
  const stored = new Map<PartName, Uint8Array>();
  for (const { part, digest, size } of head.parts) {
    const bytes = blobs.get(digest);
    if (!bytes) return refuse(issue('part_missing', part));
    if (bytes.length !== size || await digestOf(bytes) !== digest) return refuse(issue('not_as_stated', part));
    stored.set(part, bytes);
  }
  const config = readConfig(stored.get('config')!);
  if (!config) return refuse(issue('json_form', 'config'));
  const [wrong] = configIssues(config);
  if (wrong) return refuse(wrong);
  const spec = stored.get('spec')!;
  if (config.spec !== await digestOf(spec)) return refuse(issue('not_as_stated', 'spec'));
  if (!isSpec(spec)) return refuse(issue('value_form', 'spec'));

  const files: Record<ArchiveName, readonly PackageFile[]> = { worker: [], assets: [], migrations: [] };
  for (const part of ['worker', 'assets', 'migrations'] as const) {
    const bytes = stored.get(part);
    const facts = config[part];
    if (!bytes !== !facts) return refuse(issue('not_as_stated', part));
    if (!bytes || !facts) continue;
    const list = typeof facts.files === 'number' ? null : facts.files;
    const stated = { files: typeof facts.files === 'number' ? facts.files : facts.files.length, bytes: facts.bytes };
    const read = readArchive(bytes, stated, { code: part === 'worker' });
    if (!read.ok) return refuse(inside(part, read.issue));
    for (const [at, file] of read.files.entries()) {
      const fact = list?.[at];
      if (fact && (fact.path !== file.path || fact.size !== file.bytes.length || fact.digest !== await digestOf(file.bytes))) {
        return refuse(issue('not_as_stated', part + '/' + file.path));
      }
    }
    files[part] = read.files;
  }
  const [mistaken] = contentIssues(config, files);
  if (mistaken) return refuse(mistaken);
  const toolBytes = stored.get('tools');
  const tools = toolBytes && readSortedJson(toolBytes);
  if (toolBytes && tools === undefined) return refuse(issue('json_form', 'tools'));
  return Object.freeze({
    ok: true, digest, size: manifest.length, config, spec, ...files, ...(tools !== undefined && { tools }),
  });
}
