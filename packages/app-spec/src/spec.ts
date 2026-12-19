// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

/**
 * A field of a document after the check of its form. Undefined: it is not there. Null: it is there, but it is wrong and
 * has an issue already, so a rule must not guess what was meant.
 */
export type Field<T> = T | null | undefined;

type List<T> = Field<readonly Field<T>[]>;

export const isThere = (value: unknown): boolean => value !== undefined;

/** Whether the name of every entry is known. */
export const everyHasName = (list: List<{ readonly name: Field<string> }>): boolean =>
  list !== null && (list ?? []).every(entry => entry?.name);

/** The first entry with each name. */
export function byName<T extends { readonly name: Field<string> }>(list: Field<readonly Field<T>[]>): Map<string, T> {
  const found = new Map<string, T>();
  for (const [entry] of entries(list)) if (entry.name && !found.has(entry.name)) found.set(entry.name, entry);
  return found;
}

/** The correct entries of a list with their positions. */
export function entries<T>(list: Field<readonly Field<T>[]>): (readonly [entry: T, at: number])[] {
  return (list ?? []).flatMap((entry, at) => entry === null || entry === undefined ? [] : [[entry, at] as const]);
}

export interface Call {
  readonly name: Field<string>;
  readonly component: Field<string>;
  readonly command: Field<unknown>;
  readonly http: Field<{ readonly authEnv: Field<string> }>;
}

export interface Probe {
  readonly http: Field<string>;
  readonly tcp: Field<true>;
}

export interface Component {
  readonly name: Field<string>;
  readonly role: Field<'web' | 'worker'>;
  readonly port: Field<number>;
  readonly replicas: Field<number>;
  readonly probes: Field<Readonly<Record<string, Field<Probe>>>>;
  readonly resources: Field<Readonly<Record<'cpu' | 'memory' | 'cpuLimit' | 'memoryLimit', Field<string>>>>;
  readonly volumes: List<{ readonly size: Field<string> }>;
}

export interface Setting {
  readonly name: Field<string>;
  readonly secret: Field<boolean>;
  readonly phase: Field<'runtime' | 'build' | 'both'>;
  readonly value: Field<string>;
  readonly from: Field<string>;
  readonly template: Field<string>;
  readonly generate: Field<{
    readonly kind: Field<'base64' | 'hex' | 'chars' | 'uuid' | 'keypair'>;
    readonly bytes: Field<number>;
    readonly length: Field<number>;
    readonly alphabet: Field<'alnum' | 'alnum-symbols' | 'hex-lower' | 'base64url'>;
    readonly keypair: Field<Readonly<Record<'type' | 'format' | 'passwordEnv', Field<string>>>>;
  }>;
  readonly prompt: Field<{ readonly example: Field<string> }>;
  readonly validate: Field<Readonly<Record<'length' | 'minLength' | 'maxLength', Field<number>>> & { readonly pattern: Field<string> }>;
}

export interface DependencyBlock {
  readonly directUrl?: Field<boolean>;
  readonly buckets?: List<string>;
  readonly publicBuckets?: List<string>;
}

/** The fields that the rules read. */
export interface Spec {
  readonly source: Field<{ readonly relation: Field<'fork' | 'private-copy' | 'link'>; readonly upstream: Field<unknown> }>;
  readonly license: Field<Readonly<Record<'spdx' | 'class' | 'sourceOfferUrl', Field<string>>>>;
  readonly runtime: Field<{ readonly form: Field<'container' | 'worker' | 'static'> }>;
  readonly build: Field<{
    readonly strategy: Field<'dockerfile' | 'image' | 'auto' | 'none'>;
    readonly image: Field<string>;
    readonly args: List<Readonly<Record<'name' | 'value' | 'fromEnv', Field<string>>>>;
    readonly resources: Field<{ readonly memory: Field<string> }>;
  }>;
  readonly components: List<Component>;
  readonly dependencies: Field<Readonly<Record<'postgres' | 'redis' | 'objectStorage' | 'smtp', Field<DependencyBlock>>>>;
  readonly needs: List<{ readonly name: Field<string>; readonly type: Field<string> }>;
  readonly env: List<Setting>;
  readonly jobs: List<Call>;
  readonly cron: List<Call & { readonly schedule: Field<string> }>;
  readonly smoke: List<Call>;
  readonly checks: List<{ readonly name: Field<string>; readonly required: Field<boolean> }>;
  readonly domains: Field<{ readonly primaryComponent: Field<string>; readonly publicUrlEnv: List<string> }>;
  readonly upstreamSync: Field<{ readonly schedule: Field<string> }>;
  readonly upstreamPullRequests: Field<Readonly<Record<'enabled' | 'requireApproval', Field<boolean>>>>;
}
