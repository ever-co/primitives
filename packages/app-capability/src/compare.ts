// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { appSpecVersionOf, compareIssues, issueOf, originOf, resolveDocument, type AppIssue, type AppIssueCode } from '@ever-co/app-spec';
import { isBlock, type Block, type CapabilityReport, type OfferedNeed } from './report.js';

/** What a target does for one need of the app. */
export interface ResolvedNeed {
  /** Place of the need in the document, as a JSON Pointer. */
  readonly path: string;
  readonly name: string;
  readonly type: string;
  /**
   * `new`: the target makes it. `external`: the target does not have it, and the person gives the address of an own one.
   * `off`: the target does not have it, and the app works without it.
   */
  readonly how: 'new' | 'external' | 'off';
  /** The engine of a database that the target makes. */
  readonly engine?: string;
  /** Whether the data stays in the region, if the report says it. */
  readonly region?: string;
}

export interface Comparison {
  /** What is in the way. Without an issue of the level `error` the app can run there. */
  readonly issues: readonly AppIssue[];
  /** The first form of the app that the target runs. */
  readonly form?: string;
  /** The needs that are settled, in the order of the document. A need with an issue is not here. */
  readonly needs: readonly ResolvedNeed[];
  /** If the app cannot run there, the other targets where it can, in the order in which they were given. */
  readonly fits: readonly string[];
}

export interface ComparisonOptions {
  /** Name of the environment, such as `staging`. */
  readonly environment?: string;
  /** Reports of other targets. */
  readonly others?: readonly CapabilityReport[];
}

/** One finding before its place in the document is known. */
type Problem = readonly [code: AppIssueCode, path: string, params?: AppIssue['params']];

/** Types of needs that a target has to offer. An `app` and the hosts of `outbound` are only addresses. */
const offeredTypes: ReadonlySet<unknown> = new Set([
  'sql', 'files', 'keyValue', 'queue', 'state', 'cache', 'vectors', 'browser', 'steps', 'images', 'metrics',
]);
/** Types that live inside a worker. */
const workerTypes: ReadonlySet<unknown> = new Set(['state', 'steps']);

/** Options with named values. `eventual` and `false` ask for nothing, so every target has them. */
const options = [
  ['consistency', wanted => typeof wanted === 'string' && wanted !== 'eventual'], ['metric', wanted => typeof wanted === 'string'],
  ['deadLetter', wanted => wanted === true], ['public', wanted => wanted === true],
] as const satisfies readonly (readonly [string, (wanted: unknown) => boolean])[];

/** The needs that the short form `dependencies` stands for. */
const short = [['postgres', 'sql'], ['redis', 'cache'], ['objectStorage', 'files']] as const;

const blockOf = (value: unknown): Block => isBlock(value) ? value : {};
const listOf = (value: unknown): readonly unknown[] => Array.isArray(value) ? value : [];
const textOf = (value: unknown): string | undefined => typeof value === 'string' ? value : undefined;
const own = <T>(block: Readonly<Record<string, T>> | null | undefined, name: string): T | undefined =>
  block && Object.hasOwn(block, name) ? block[name] : undefined;
const offeredOf = (names: readonly string[] | null | undefined) => names?.length ? { offered: names.join(', ') } : {};

/** An amount as an issue shows it. */
const whole = (amount: number): number => Math.min(amount, 0xffff_ffff);

function limitProblem(limit: string, path: string, wanted: unknown, offered: number | null | undefined): Problem[] {
  if (typeof wanted !== 'number' || typeof offered !== 'number' || wanted <= offered) return [];
  return [['limit_above_target', path, { limit, wanted: whole(Math.ceil(wanted)), offered: whole(Math.floor(offered)) }]];
}

/** Memory in MiB. */
function memoryOf(text: unknown): number | undefined {
  const found = typeof text === 'string' ? /^([0-9]+)(Mi|Gi)$/.exec(text) : null;
  return found ? Number(found[1]) * (found[2] === 'Gi' ? 1024 : 1) : undefined;
}

/** Whether a version such as `17.2` is at least the wanted one. A part that is not there is 0. */
function isAtLeast(version: string, wanted: string): boolean {
  const partsOf = (text: string) => text.split('.').map(part => /^[0-9]+$/.test(part) ? part.replace(/^0+/, '') : undefined);
  const [have, want] = [partsOf(version), partsOf(wanted)];
  if (have.includes(undefined) || want.includes(undefined)) return false;
  for (const [at, part = ''] of want.entries()) {
    const other = have[at] ?? '';
    if (other.length !== part.length) return other.length > part.length;
    if (other !== part) return other > part;
  }
  return true;
}

/** The first engine of the app that the target has. */
function engineOf(wanted: unknown, offered: readonly string[]): string | undefined {
  for (const engine of listOf(wanted)) {
    if (engine === 'any' && offered.length > 0) return offered[0];
    const found = offered.find(name => name === engine);
    if (found !== undefined) return found;
  }
  return undefined;
}

/** What an app asks of a need that the target has. */
function optionProblems(need: Block, path: string, engine: string, offer: OfferedNeed): Problem[] {
  const found: Problem[] = [];
  const extensions = own(offer.extensions, engine);
  for (const [at, extension] of listOf(need['extensions']).entries()) {
    if (!extensions?.some(name => name === extension)) found.push(['need_option_missing', `${path}/extensions/${at}`]);
  }
  const version = textOf(need['version']);
  if (version !== undefined) {
    const offered = own(offer.versions, engine);
    if (offered === undefined || !isAtLeast(offered, version)) {
      found.push(['need_option_missing', path + '/version', offered === undefined ? {} : { offered }]);
    }
  }
  for (const [name, isAsked] of options) {
    const wanted = need[name];
    const offered: readonly unknown[] = offer.options?.[name] ?? [];
    if (isAsked(wanted) && !offered.includes(wanted)) found.push(['need_option_missing', `${path}/${name}`, offeredOf(offered.map(String))]);
  }
  for (const name of ['maxObjectMb', 'maxRetries', 'dimensions']) {
    found.push(...limitProblem(name, `${path}/${name}`, need[name], own(offer.limits, name)));
  }
  return found;
}

/** Compare a document with one target. */
function judge(source: unknown, report: CapabilityReport, environment: string | undefined): Omit<Comparison, 'fits'> {
  const { kind, plan } = report;
  const targets = blockOf(blockOf(blockOf(source)['spec'])['targets']);
  if (!kind.startsWith('x-') && blockOf(own(targets, kind))['supported'] === false && appSpecVersionOf(source) !== 1) {
    const step = kind.replaceAll('~', '~0').replaceAll('/', '~1');
    return { issues: [issueOf('target_excluded', `/spec/targets/${step}/supported`)], needs: [] };
  }
  const { document, origins } = resolveDocument(source, { target: kind, ...(environment !== undefined && { environment }) });
  const spec = blockOf(blockOf(document)['spec']);
  const problems: Problem[] = [];
  const offered = report.forms ?? [];

  const runtime = blockOf(spec['runtime']);
  const forms = [runtime, ...listOf(runtime['alternatives']).map(blockOf)].map((entry, at) => ({
    entry, path: at === 0 ? 'runtime' : `runtime/alternatives/${at - 1}`,
    form: at === 0 && entry['form'] === undefined ? 'container' : textOf(entry['form']),
  }));
  const chosen = forms.find(({ form }) => form !== undefined && offered.includes(form));
  if (!chosen) problems.push(['form_unavailable', 'runtime/form', { what: 'form', ...offeredOf(offered) }]);

  const components = listOf(spec['components']).map(blockOf);
  if (chosen && !report.helpers?.includes(chosen.form!)) {
    // In the form `container` the primary web component is the app itself. Everything else helps it.
    const primary = blockOf(spec['domains'])['primaryComponent'];
    const app = forms.some(({ form }) => form === 'container')
      ? components.findIndex(({ name, role }) => role === 'web' && (primary === undefined || name === primary)) : -1;
    for (const at of components.keys()) if (at !== app) problems.push(['form_unavailable', `components/${at}`, { what: 'container beside the app' }]);
  }
  if (chosen?.form === 'worker') {
    const limits = blockOf(blockOf(chosen.entry['worker'])['limits']);
    const path = chosen.path + '/worker/limits/';
    problems.push(...limitProblem('cpuMs', path + 'cpuMs', limits['cpuMs'], plan?.cpuMs));
    problems.push(...limitProblem('memoryMb', path + 'memory', memoryOf(limits['memory']), plan?.memoryMb));
  }
  const schedules = listOf(spec['cron']).filter(entry => blockOf(entry)['enabled'] !== false).length;
  problems.push(...limitProblem('schedules', 'cron', schedules, plan?.schedules));
  if (blockOf(blockOf(spec['access'])['signIn'])['mode'] === 'headers' && (report.privateNetwork !== true || kind === 'local')) {
    problems.push(['sign_in_mode_unavailable', 'access/signIn/mode']);
  }
  const mail = blockOf(spec['mail']);
  if (mail['sends'] === true && !report.services?.mail) problems.push(['service_unavailable', 'mail/sends', { what: 'send mail' }]);
  if (isBlock(mail['receives']) && !report.services?.mailIn) problems.push(['service_unavailable', 'mail/receives', { what: 'get mail' }]);

  const needs: ResolvedNeed[] = [];
  function settle(need: Block, name: string, type: string, path: string, engines: unknown, engineField: string): void {
    const offer = own(report.needs, type);
    const isThere = offer?.available === true;
    const [has, found]: [readonly string[], Problem[]] = [isThere && offer.engines || [], []];
    const engine = type === 'sql' ? engineOf(engines, has) : undefined;
    const form = workerTypes.has(type) && chosen && chosen.form !== 'worker' ? { form: 'worker' } : undefined;
    if (type === 'sql' && engine === undefined) found.push(['sql_engine_unavailable', path + engineField, offeredOf(has)]);
    else if (!isThere || form) found.push(['need_unavailable', path, { type, ...(isThere && form) }]);
    else found.push(...optionProblems(need, path, engine ?? 'redis', offer));
    const how = !found.length ? 'new' : need['external'] === 'allowed' ? 'external' : need['optional'] === true ? 'off' : undefined;
    if (!how) return void problems.push(...found);
    needs.push({
      path: originOf(origins, '/spec/' + path), name, type, how,
      ...(how === 'new' && engine !== undefined && { engine }),
      ...(how === 'new' && typeof offer?.region === 'string' && { region: offer.region }),
    });
  }
  for (const [name, type] of short) {
    const block = blockOf(spec['dependencies'])[name];
    if (isBlock(block)) settle(block, name, type, 'dependencies/' + name, [name], '');
  }
  for (const [at, entry] of listOf(spec['needs']).entries()) {
    const need = blockOf(entry);
    const [name, type] = [textOf(need['name']), textOf(need['type'])];
    if (name !== undefined && type !== undefined && offeredTypes.has(type)) settle(need, name, type, `needs/${at}`, need['engines'], '/engines');
  }
  if (chosen?.form === 'container' && needs.some(({ engine }) => engine === 'sqlite')) {
    for (const [at, { replicas }] of components.entries()) {
      if (typeof replicas === 'number' && replicas > 1) problems.push(['sqlite_one_copy', `components/${at}/replicas`]);
    }
  }
  const issues = problems.map(([code, path, params]) => issueOf(code, originOf(origins, '/spec/' + path), params)).sort(compareIssues);
  return { issues, ...(chosen && { form: chosen.form! }), needs };
}

/**
 * Whether an app can run on a target, and what the target does for each of its needs. Pure and without I/O: the same
 * document and the same reports give the same answer.
 *
 * Check the document first, also for this target and environment. This function does not look for mistakes in it, and
 * reads what is wrong as if it were not there.
 */
export function compareWithTarget(
  document: unknown, report: CapabilityReport, { environment, others = [] }: ComparisonOptions = {},
): Comparison {
  const found = judge(document, report, environment);
  const isRefused = ({ issues }: Pick<Comparison, 'issues'>) => issues.some(({ level }) => level === 'error');
  const fits = !isRefused(found) ? [] : others
    .filter(other => typeof other.target === 'string' && !isRefused(judge(document, other, environment)))
    .map(other => other.target!);
  return { ...found, fits };
}
