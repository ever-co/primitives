// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { appSpecVersionOf, checkForm, isObject, step, withHint, type Finding } from './form.js';
import { compareIssues, compareSteps, issueOf, newestAppSpecVersion, type AppIssue } from './issues.js';
import { checkRules, type AppFacts } from './rules.js';
import type { Spec } from './spec.js';

const mostLevels = 12;
const mostHints = 200;

/**
 * Whether a block or a list in the value lies too deep. An alias in a YAML file makes the same block appear at several
 * places, so a block that was already searched at this level or further down is not searched again.
 */
function isTooDeep(value: unknown, level: number, searched: Map<unknown, number>): boolean {
  if (!isObject(value) && !Array.isArray(value)) return false;
  if (level > mostLevels) return true;
  if ((searched.get(value) ?? 0) >= level) return false;
  const children: unknown[] = Array.isArray(value) ? value : Object.values(value);
  if (children.some(child => isTooDeep(child, level + 1, searched))) return true;
  searched.set(value, level);
  return false;
}

/** The first block or list that lies too deep, in the order of the paths. */
function firstTooDeep(value: unknown, path: string, level: number, searched: Map<unknown, number>): AppIssue {
  if (level > mostLevels) {
    return issueOf('out_of_range', path, { what: 'depth of nesting', bound: 'at most', limit: mostLevels, depth: level });
  }
  const deep = Object.entries(value as object)
    .filter(([, child]) => isTooDeep(child, level + 1, searched))
    .map(([key, child]) => [step(key), child] as const);
  const [place, child] = deep.reduce((first, next) => compareSteps(next[0].slice(1), first[0].slice(1)) < 0 ? next : first);
  return firstTooDeep(child, path + place, level + 1, searched);
}

/**
 * Check a document that a YAML or JSON parser has read. It runs nothing, reads nothing else and changes nothing.
 * The issues come sorted: errors first, then by place, then by code. A document that is nested too deeply gets only
 * one issue. Only the first 200 issues name a similar field.
 *
 * Some rules need to know more than the document. Give what you know in `facts`.
 */
export function checkDocument(document: unknown, facts: AppFacts = {}): AppIssue[] {
  const spec = isObject(document) ? document['spec'] : undefined;
  const searched = new Map<unknown, number>();
  if (isTooDeep(spec, 1, searched)) return [firstTooDeep(spec, '/spec', 1, searched)];
  const { findings, value } = checkForm(document);
  const checked = isObject(value) ? value['spec'] : undefined;
  const version = appSpecVersionOf(document) ?? newestAppSpecVersion;
  const broken = isObject(checked) ? checkRules(checked as unknown as Spec, version, facts) : [];
  return [...findings, ...broken.map((issue): Finding => ({ issue }))]
    .sort((a, b) => compareIssues(a.issue, b.issue))
    .map((finding, at) => at < mostHints ? withHint(finding) : finding.issue);
}
