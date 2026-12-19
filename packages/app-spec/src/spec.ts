// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

/**
 * A field of a document after the check of its form. Undefined: it is not there. Null: it is there, but it is wrong and
 * has an issue already, so a rule must not guess what was meant.
 */
export type Field<T> = T | null | undefined;

type List<T> = Field<readonly Field<T>[]>;

export interface Call {
  readonly name: Field<string>;
  readonly component: Field<string>;
  readonly command: Field<unknown>;
  readonly http: Field<unknown>;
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
  readonly value: Field<string>;
  readonly from: Field<string>;
  readonly template: Field<string>;
  readonly generate: Field<{
    readonly kind: Field<'base64' | 'hex' | 'chars' | 'uuid' | 'keypair'>;
    readonly keypair: Field<Readonly<Record<'type' | 'format' | 'passwordEnv', Field<string>>>>;
  }>;
  readonly prompt: Field<{ readonly example: Field<string> }>;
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
  readonly dependencies: Field<{
    readonly objectStorage: Field<{ readonly buckets: List<string>; readonly publicBuckets: List<string> }>;
  }>;
  readonly env: List<Setting>;
  readonly jobs: List<Call>;
  readonly cron: List<Call & { readonly schedule: Field<string> }>;
  readonly smoke: List<Call>;
  readonly checks: List<{ readonly name: Field<string>; readonly required: Field<boolean> }>;
  readonly domains: Field<{ readonly primaryComponent: Field<string> }>;
  readonly upstreamSync: Field<{ readonly schedule: Field<string> }>;
  readonly upstreamPullRequests: Field<Readonly<Record<'enabled' | 'requireApproval', Field<boolean>>>>;
}
