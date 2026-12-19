// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { lengthOf, looksAround, samplesOf } from './generated.js';
import type { AppIssue, AppIssueCode } from './issues.js';
import { outputs, referenceIn, referencesIn, secretOutputs, type Reference } from './reference.js';
import { entries, isThere, type Call, type Component, type Field, type Setting, type Spec } from './spec.js';

export type Report = (code: AppIssueCode, path: string, params?: AppIssue['params'], more?: Partial<Pick<AppIssue, 'fix' | 'level'>>) => void;

/** What the rules know about the components and the form of an app. */
export interface Known {
  readonly components: ReadonlyMap<string, Component>;
  /** Whether the name and the role of every component are known. */
  readonly complete: boolean;
  /** Whether an address leads to the app, as far as it is known. */
  readonly hasAddress: boolean;
  /** Undefined when it is not known. */
  readonly runsContainers: boolean | undefined;
}

const mostLevels = 10;
const anySetting = 'a setting of `env` with this name';
const needsWithAddress: readonly unknown[] = ['app', 'cache', 'keyValue', 'sql'];

type NeedNamed = (name: string) => { readonly type: Field<string> } | undefined;

/** What a reference needs and does not find. Undefined when everything is there or nobody can know it. */
function missing(reference: Reference, spec: Spec, known: Known, needNamed: NeedNamed): string | undefined {
  switch (reference.to) {
    case 'address':
      return known.hasAddress ? undefined : 'a component with the role `web`';
    case 'commit': {
      const strategy = spec.build === null ? null : spec.build?.strategy;
      const builds = strategy === null || strategy === 'dockerfile' || strategy === 'auto';
      return builds || known.runsContainers !== true ? undefined : '`dockerfile` or `auto` as `build.strategy`';
    }
    case 'component': {
      const found = known.components.get(reference.name);
      const fits = found ? found.role !== 'worker' : !known.complete;
      return fits ? undefined : 'a component with this name and the role `web`';
    }
    case 'need': {
      const found = needNamed(reference.name);
      const complete = spec.needs !== null && (spec.needs ?? []).every(need => need?.name);
      const inContainers = found?.type === 'sql' || found?.type === 'keyValue';
      const fits = found
        ? !found.type || needsWithAddress.includes(found.type) && !(inContainers && known.runsContainers === false)
        : !complete;
      return fits ? undefined : 'a need with this name that has an address';
    }
    case 'output': {
      const { of, output } = reference;
      const block = spec.dependencies === null ? null : spec.dependencies?.[of];
      if (block === null) return undefined;
      if (!block) return `\`dependencies.${of}\``;
      if (output === 'directUrl' && of === 'postgres') {
        return block.directUrl || block.directUrl === null ? undefined : '`dependencies.postgres.directUrl: true`';
      }
      if ((outputs[of] as readonly string[]).includes(output)) return undefined;
      if (of === 'objectStorage' && output.startsWith('bucket.')) {
        const { buckets } = block;
        const fits = !buckets || buckets.includes(output.slice(7)) || buckets.includes(null);
        return fits ? undefined : 'a bucket of `dependencies.objectStorage.buckets` with this name';
      }
      return `one of ${outputs[of].join(', ')}`;
    }
    default:
      return undefined;
  }
}

/** Everything that can be reached from the given places. */
function reachable(from: readonly number[], steps: readonly (readonly number[])[]): Set<number> {
  const found = new Set(from);
  for (const at of found) for (const next of steps[at]!) found.add(next);
  return found;
}

/** Check where the values of the settings come from, and who uses them. */
export function checkSettings(
  spec: Spec, version: number, known: Known, report: Report, matches?: (pattern: string, text: string) => boolean | undefined,
): void {
  const settings = entries(spec.env);
  const needs = new Map(entries(spec.needs).map(([need]) => [need.name, need] as const).reverse());
  const complete = spec.env !== null && (spec.env ?? []).every(setting => setting?.name);
  const positions = new Map<string, number>();
  for (const [{ name }, at] of settings) if (name && !positions.has(name)) positions.set(name, at);
  const size = spec.env?.length ?? 0;
  const uses: number[][] = Array.from({ length: size }, () => []);
  const usedBy: number[][] = Array.from({ length: size }, () => []);

  const settingAt = (at: number) => spec.env![at]!;
  const isMarked = ({ secret, generate }: Setting) => secret === true || isThere(generate);
  const phaseOf = ({ phase }: Setting) => phase === undefined ? 'runtime' : phase;

  /** Take note of everything that one setting refers to. The result says whether one of them is a secret. */
  function follow(entry: Setting, at: number): boolean {
    let takesSecret = false;
    const follows = (field: string, references: readonly (Reference | undefined)[]) => references.forEach((reference, index) => {
      const path = `env/${at}/${field}`;
      const place: AppIssue['params'] = references.length > 1 ? { number: index + 1 } : {};
      if (!reference) return report('reference_syntax', path, place);
      const target = reference.to === 'setting' ? positions.get(reference.name) : undefined;
      const expected = reference.to === 'setting'
        ? target === undefined && complete ? anySetting : undefined
        : missing(reference, spec, known, name => needs.get(name));
      if (expected !== undefined) report('reference_unresolved', path, { expected, ...place });
      if (reference.to === 'output') takesSecret ||= secretOutputs.has(reference.output);
      if (reference.to === 'need') {
        const type = needs.get(reference.name)?.type;
        takesSecret ||= type === 'cache' || type === 'keyValue' || type === 'sql';
      }
      if (target === undefined) return;
      uses[at]!.push(target);
      usedBy[target]!.push(at);
      const [phase, other] = [phaseOf(entry), phaseOf(settingAt(target))];
      if (phase && other && other !== 'both' && other !== phase) report('phase_mismatch', path, { phase, ...place });
    });
    if (typeof entry.from === 'string') follows('from', [referenceIn(entry.from, version)]);
    if (typeof entry.template === 'string') follows('template', referencesIn(entry.template, version));
    return takesSecret;
  }

  /** Settings that use each other in a circle, and templates that lie too deep in each other. */
  function nesting(): void {
    const open = uses.map(list => list.length);
    const depth = uses.map(() => 1);
    const done = open.flatMap((count, at) => count ? [] : [at]);
    for (const at of done) {
      for (const user of usedBy[at]!) {
        depth[user] = Math.max(depth[user]!, depth[at]! + 1);
        if (--open[user]! === 0) done.push(user);
      }
    }
    for (const at of done) {
      // The ones above it are too deep only because this one is.
      if (depth[at] === mostLevels + 1) report('template_too_deep', `env/${at}/template`, { limit: mostLevels });
    }
    // Every setting that is left leads into a circle.
    const walks = new Map<number, number>();
    for (const start of open.keys()) {
      let at = start;
      for (; open[at] && !walks.has(at); at = uses[at]!.find(next => open[next])!) walks.set(at, start);
      if (!open[at] || walks.get(at) !== start) continue;
      const circle = [at];
      for (let next = uses[at]!.find(one => open[one])!; next !== at; next = uses[next]!.find(one => open[one])!) circle.push(next);
      const first = circle.indexOf(Math.min(...circle));
      const inOrder = [...circle.slice(first), ...circle.slice(0, first)];
      report('template_cycle', `env/${inOrder[0]}/template`, { entries: inOrder.map(one => `/spec/env/${one}`).join(', ') });
    }
  }

  function generated({ generate, validate }: Setting, path: string): void {
    if (!validate) return;
    const { length, maxLength, minLength, pattern } = validate;
    const made = generate ? lengthOf(generate) : undefined;
    const conflict = (field: string) =>
      report('generate_validate_conflict', `${path}/${field}`, typeof made === 'number' ? { generated: made } : {});
    if (made !== undefined && typeof length === 'number' && length !== made) conflict('length');
    if (typeof made === 'number' && minLength && made < minLength) conflict('minLength');
    if (typeof made === 'number' && maxLength && made > maxLength) conflict('maxLength');
    if (typeof pattern !== 'string') return;
    const samples = generate ? samplesOf(generate) : [];
    const answers = looksAround(pattern) ? [undefined] : matches ? (samples.length ? samples : ['']).map(text => matches(pattern, text)) : [];
    if (answers.includes(undefined)) report('pattern_unsupported', path + '/pattern');
    else if (samples.length && answers.includes(false)) conflict('pattern');
  }

  const takeSecrets = new Set(settings.filter(([entry, at]) => follow(entry, at)).map(([, at]) => at));
  const secrets = reachable(settings.filter(([entry, at]) => isMarked(entry) || takeSecrets.has(at)).map(([, at]) => at), usedBy);
  for (const [entry, at] of settings) {
    const path = `env/${at}/secret`;
    if (secrets.has(at) && !isMarked(entry) && entry.secret !== null) {
      report('secret_reference_not_secret', path, {}, { fix: { path: '/spec/' + path, value: true } });
    }
    generated(entry, `env/${at}/validate`);
  }
  nesting();

  for (const [{ fromEnv }, at] of entries(spec.build?.args)) {
    if (typeof fromEnv !== 'string') continue;
    const path = `build/args/${at}/fromEnv`;
    const target = positions.get(fromEnv);
    if (target === undefined) {
      if (complete) report('reference_unresolved', path, { expected: anySetting });
      continue;
    }
    if (phaseOf(settingAt(target)) === 'runtime') report('phase_mismatch', path, { phase: 'build' });
    if (secrets.has(target)) report('secret_build_arg', path);
  }
  for (const list of ['jobs', 'cron'] as const) {
    for (const [{ http }, at] of entries<Call>(spec[list])) {
      if (typeof http?.authEnv !== 'string') continue;
      const target = positions.get(http.authEnv);
      const isWrong = target === undefined ? complete : !secrets.has(target) && settingAt(target).secret !== null;
      const reason = target === undefined ? 'unknown_name' : 'not_secret';
      if (isWrong) report('auth_env_not_secret', `${list}/${at}/http/authEnv`, { reason });
    }
  }
  for (const [name, at] of entries(spec.domains?.publicUrlEnv)) {
    if (complete && !positions.has(name)) report('reference_unresolved', `domains/publicUrlEnv/${at}`, { expected: anySetting });
  }
}
