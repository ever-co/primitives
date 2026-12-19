// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { isDigest, record, type PackageConfig, type PackageForm } from './config.js';
import { readSortedJson, writeSortedJson } from './json.js';
import { issue, type PackageIssue } from './paths.js';

export type PartName = 'assets' | 'config' | 'migrations' | 'spec' | 'tools' | 'worker';

/** One stored part of a package, as a registry names it. */
export interface PackagePart {
  readonly part: PartName;
  readonly mediaType: string;
  readonly digest: string;
  readonly size: number;
}

export type ManifestRead =
  | { readonly ok: true; readonly parts: readonly PackagePart[] }
  | { readonly ok: false; readonly issue: PackageIssue };

export interface IndexEntry {
  readonly form: PackageForm;
  readonly digest: string;
  readonly size: number;
}

/** What names one package: the digest and size of its manifest, and its configuration. */
export interface PackageHead {
  readonly digest: string;
  readonly size: number;
  readonly config: PackageConfig;
}

export type IndexWritten =
  | { readonly ok: true; readonly digest: string; readonly index: Uint8Array }
  | { readonly ok: false; readonly issues: readonly PackageIssue[] };

export type IndexRead =
  | { readonly ok: true; readonly packages: readonly IndexEntry[] }
  | { readonly ok: false; readonly issue: PackageIssue };

const manifestType = 'application/vnd.oci.image.manifest.v1+json';
const indexType = 'application/vnd.oci.image.index.v1+json';
const formKey = 'co.ever.app.form';

/** The media types of all parts, in the order of the manifest. */
export const mediaTypes: Readonly<Record<PartName, string>> = Object.freeze({
  config: 'application/vnd.ever.app.v1+json',
  spec: 'application/vnd.ever.app.spec.v2+yaml',
  worker: 'application/vnd.ever.app.worker.v1.tar',
  assets: 'application/vnd.ever.app.assets.v1.tar',
  migrations: 'application/vnd.ever.app.migrations.v1.tar',
  tools: 'application/vnd.ever.app.tools.v1+json',
});

export async function digestOf(bytes: Uint8Array): Promise<string> {
  const hash = new Uint8Array(await globalThis.crypto.subtle.digest('SHA-256', bytes as Uint8Array<ArrayBuffer>));
  return 'sha256:' + Array.from(hash, byte => byte.toString(16).padStart(2, '0')).join('');
}

const text = (value: unknown) => typeof value === 'string';
const size = (value: unknown) => Number.isSafeInteger(value) && (value as number) >= 0;
const exactly = (expected: unknown) => (value: unknown) => value === expected;
const digest = (value: unknown) => typeof value === 'string' && isDigest(value);

type Stored = Omit<PackagePart, 'part'>;
const isStored = record({ mediaType: text, digest, size });
const isManifest = record({
  schemaVersion: exactly(2), mediaType: exactly(manifestType), config: isStored,
  layers: value => Array.isArray(value) && value.every(isStored),
});
const isIndex = record({
  schemaVersion: exactly(2), mediaType: exactly(indexType),
  manifests: value => Array.isArray(value) && value.length > 0 && value.every(record({
    mediaType: exactly(manifestType), digest, size,
    annotations: record({ [formKey]: form => form === 'container' || form === 'static' || form === 'worker' }),
  })),
});

export function writeManifest(parts: readonly PackagePart[]): Uint8Array {
  const [config, ...layers] = parts.map(({ mediaType, digest, size }) => ({ mediaType, digest, size }));
  return writeSortedJson({ schemaVersion: 2, mediaType: manifestType, config, layers })!;
}

/** Check a manifest against its digest and list the parts to fetch, the configuration first. */
export async function readManifest(digest: string, manifest: Uint8Array): Promise<ManifestRead> {
  const refuse = (found: PackageIssue) => Object.freeze({ ok: false, issue: found } as const);
  if (await digestOf(manifest) !== digest) return refuse(issue('not_as_stated', 'manifest'));
  const value: unknown = readSortedJson(manifest);
  if (!isManifest(value)) return refuse(issue('json_form', 'manifest'));
  const { config, layers } = value as { config: Stored; layers: Stored[] };
  const order = Object.entries(mediaTypes) as [PartName, string][];
  const places = [config, ...layers].map(stored => order.findIndex(([, mediaType]) => mediaType === stored.mediaType));
  // The first two parts are always there. All others stand in their order and at most once.
  if (places[0] !== 0 || places[1] !== 1 || places.some((place, at) => at > 0 && place <= places[at - 1]!)) {
    return refuse(issue('json_form', 'manifest'));
  }
  const parts = [config, ...layers].map((stored, at) => Object.freeze({ part: order[places[at]!]![0], ...stored }));
  return Object.freeze({ ok: true, parts: Object.freeze(parts) });
}

/** Bind the packages of one app that were built in several forms, in the order of preference. */
export async function writeIndex(packages: readonly PackageHead[]): Promise<IndexWritten> {
  const manifests = packages.map(({ digest, size, config }) =>
    ({ mediaType: manifestType, digest, size, annotations: { [formKey]: config.form } }));
  const value = { schemaVersion: 2, mediaType: indexType, manifests };
  const forms = packages.map(({ config }) => config.form);
  const same = (['commit', 'name', 'spec', 'version'] as const)
    .filter(key => packages.some(({ config }) => config[key] !== packages[0]!.config[key]));
  const issues = [
    ...(packages.length ? [] : [issue('part_missing', 'index')]),
    ...same.map(key => issue('not_one_app', key)),
    ...forms.filter((form, at) => forms.indexOf(form) !== at).map(form => issue('form_twice', form)),
    ...(packages.length && !isIndex(value) ? [issue('json_form', 'index')] : []),
  ];
  if (issues.length) return Object.freeze({ ok: false, issues: Object.freeze(issues) });
  const index = writeSortedJson(value)!;
  return Object.freeze({ ok: true, digest: await digestOf(index), index });
}

/** Check an index against its digest and list its packages. */
export async function readIndex(digest: string, index: Uint8Array): Promise<IndexRead> {
  const refuse = (found: PackageIssue) => Object.freeze({ ok: false, issue: found } as const);
  if (await digestOf(index) !== digest) return refuse(issue('not_as_stated', 'index'));
  const value: unknown = readSortedJson(index);
  if (!isIndex(value)) return refuse(issue('json_form', 'index'));
  const { manifests } = value as { manifests: (Stored & { annotations: Record<string, PackageForm> })[] };
  const packages = manifests.map(({ annotations, digest, size }) =>
    Object.freeze({ form: annotations[formKey]!, digest, size }));
  const twice = packages.find(({ form }, at) => packages.findIndex(other => other.form === form) !== at);
  if (twice) return refuse(issue('form_twice', twice.form));
  return Object.freeze({ ok: true, packages: Object.freeze(packages) });
}
