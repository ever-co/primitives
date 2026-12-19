// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import catalogue from './rules.json';

export type AppIssueLevel = 'error' | 'warning' | 'info';

export type AppIssueCode =
  | 'required' | 'invalid_type' | 'invalid_enum' | 'out_of_range' | 'pattern' | 'path_outside_repository'
  | 'unknown_field' | 'unknown_field_newer_version' | 'override_not_allowed'
  | 'needs_spec_version_2' | 'newer_version_not_effective';

/** One thing to know about a document. It never repeats a value of the document. */
export interface AppIssue {
  readonly code: AppIssueCode;
  /** Number of the rule, when the code stands for one. */
  readonly rule?: string;
  readonly level: AppIssueLevel;
  /** JSON Pointer to the place. A missing field is named by the place where it belongs. */
  readonly path: string;
  readonly params: Readonly<Record<string, string | number>>;
  /** One change that settles the issue: write this value at this place. */
  readonly fix?: { readonly path: string; readonly value: string | number };
}

/** What a code means. The sentence has the parameters in braces. */
export interface AppRule {
  readonly code: AppIssueCode;
  readonly rule?: string;
  readonly level: AppIssueLevel;
  readonly parameters: readonly string[];
  readonly message: string;
  /** A second sentence, used when its parameters are there. */
  readonly hint?: string;
}

/** The newest version of the format that this package knows. */
export const newestAppSpecVersion: number = catalogue.newest;

/** Every code with its level and sentence. A code never changes its meaning. */
export const appRules: readonly AppRule[] = Object.freeze(catalogue.codes as AppRule[]);

const byCode = new Map(appRules.map(rule => [rule.code, rule]));
const levels: readonly AppIssueLevel[] = ['error', 'warning', 'info'];

export function issueOf(
  code: AppIssueCode, path: string, params: AppIssue['params'] = {}, fix?: AppIssue['fix'],
): AppIssue {
  const { rule, level } = byCode.get(code)!;
  return Object.freeze({ code, ...(rule && { rule }), level, path, params: Object.freeze(params), ...(fix && { fix }) });
}

/** The English sentence of an issue. A product may have its own in other languages. */
export function describeIssue(issue: AppIssue): string {
  const rule = byCode.get(issue.code);
  if (!rule) return issue.code;
  const fill = (text: string) =>
    text.replace(/\{([a-z]+)\}/g, (whole, name: string) => String(issue.params[name] ?? whole));
  const wanted = [...(rule.hint ?? '').matchAll(/\{([a-z]+)\}/g)].map(match => match[1]!);
  const hint = rule.hint !== undefined && wanted.every(name => Object.hasOwn(issue.params, name));
  return fill(rule.message) + (hint ? ' ' + fill(rule.hint) : '');
}

/** Compare texts by their characters, so that every language gives the same order. */
export function compareText(a: string, b: string): number {
  const [left, right] = [[...a], [...b]];
  for (let at = 0; at < left.length && at < right.length; at++) {
    const difference = left[at]!.codePointAt(0)! - right[at]!.codePointAt(0)!;
    if (difference) return difference;
  }
  return left.length - right.length;
}

function comparePaths(a: string, b: string): number {
  const [left, right] = [a.split('/'), b.split('/')];
  for (let at = 0; at < left.length && at < right.length; at++) {
    const [x, y] = [left[at]!, right[at]!];
    const numbers = /^[0-9]+$/.test(x) && /^[0-9]+$/.test(y);
    const difference = (numbers ? x.length - y.length : 0) || compareText(x, y);
    if (difference) return difference;
  }
  return left.length - right.length;
}

/** Errors first, then by place, then by code. Entries of a list follow their position. */
export function compareIssues(a: AppIssue, b: AppIssue): number {
  return levels.indexOf(a.level) - levels.indexOf(b.level) || comparePaths(a.path, b.path) || compareText(a.code, b.code);
}
