// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { RULE_MAX_MATCH_INPUT, RULE_MAX_PATTERN_LENGTH, RULE_MATCHES_PATTERN_OPTIONS, describePattern, type IPatternVerdict } from '@ever-co/regex-safety';
import { evaluateRuleSet, resolveAttributePath, type IRule } from '@ever-co/rules';
import type { FormulaNode } from './formula-ast.js';
import { FormulaErrorCode, type IFormulaError } from './formula-error.js';
import { describeFormulaValue } from './formula-value.js';
import { type IFormulaEvaluationOptions, evaluateFormula } from './evaluator.js';

export const CONDITION_OPERATORS = [
  'EQ',
  'NEQ',
  'IN',
  'NOT_IN',
  'GT',
  'GTE',
  'LT',
  'LTE',
  'CONTAINS',
  'STARTS_WITH',
  'ENDS_WITH',
  'BETWEEN',
  'IS_NULL',
  'MATCHES'
] as const;

export type ConditionOperator = (typeof CONDITION_OPERATORS)[number];

export const CONDITION_VALUE_TYPES = ['STRING', 'NUMBER', 'DECIMAL', 'BOOLEAN', 'DATE', 'ENUM'] as const;

export type ConditionValueType = (typeof CONDITION_VALUE_TYPES)[number];

export interface IConditionRow {
  id?: string;
  attribute: string;
  operator: string;
  value?: unknown;
  valueType?: string;
  isNegated?: boolean;
  groupIndex?: number;
  priority?: number;
  isActive?: boolean;
}

export type ConditionContext = Readonly<Record<string, unknown>>;

export interface IConditionEvaluation {
  matched: boolean;
  matchedRules: string[];
  failedRules: string[];
  unresolvedAttributes: string[];
  coercionFailures: string[];
}

export type ConditionTrace = Pick<IConditionEvaluation, 'unresolvedAttributes' | 'coercionFailures'>;

export interface IConditionOptions {
  includeInactive?: boolean;
  onRefusedPattern?: (pattern: string, verdict: IPatternVerdict) => void;
}

export interface IResolvedConditionPath {
  resolved: boolean;
  value?: unknown;
}

export const resolveConditionPath = resolveAttributePath;

// A form timestamp without an offset represents UTC on every device.
// Explicit offsets and all non-date fields pass through unchanged.
function formDate(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(item => typeof item === 'string' ? formDate(item) : item);
  if (typeof value !== 'string') return value;
  return /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(?::\d{2}(?:\.\d+)?)?$/.test(value) ? value + 'Z' : value;
}

type Listener = NonNullable<IConditionOptions['onRefusedPattern']>;
const notified = new WeakMap<Listener, Set<string>>();

function reportRefusal(pattern: unknown, subject: unknown, listener: Listener | undefined): void {
  if (!listener || typeof pattern !== 'string' || typeof subject !== 'string' || subject.length > RULE_MAX_MATCH_INPUT) return;
  const seen = notified.get(listener) ?? new Set<string>();
  if (seen.has(pattern)) return;
  const verdict = describePattern(pattern, RULE_MATCHES_PATTERN_OPTIONS);
  if (verdict.safe) return;
  if (pattern.length <= RULE_MAX_PATTERN_LENGTH) {
    if (seen.size >= 500) seen.clear();
    seen.add(pattern);
    notified.set(listener, seen);
  }
  listener(pattern, verdict);
}

/** Translate the form's context once per row. Distinct slots allow the same path to be read as text or date. */
export function evaluateConditionSet(
  rows: readonly (IConditionRow | null | undefined)[] | null | undefined,
  context: ConditionContext | null | undefined,
  options: IConditionOptions = {}
): IConditionEvaluation {
  const values: Record<string, unknown> = Object.create(null);
  const names: string[] = [];
  const rules: IRule[] = [];
  for (const row of rows ?? []) {
    if (!row || (row.isActive === false && !options.includeInactive)) continue;
    const slot = String(names.length);
    names.push(row.attribute);
    const resolved = resolveConditionPath(context, row.attribute);
    const asDate = row.valueType === 'DATE';
    if (resolved.resolved) {
      values[slot] = asDate ? formDate(resolved.value) : resolved.value;
      if (row.operator === 'MATCHES') reportRefusal(row.value, resolved.value, options.onRefusedPattern);
    }
    // Read-only evaluation uses the condition fields. Ownership is supplied by the form host.
    rules.push({
      id: row.id ?? row.attribute,
      attribute: slot,
      operator: row.operator,
      value: asDate ? formDate(row.value) : row.value,
      valueType: row.valueType ?? 'STRING',
      isNegated: row.isNegated === true,
      groupIndex: row.groupIndex ?? 0,
      priority: row.priority ?? 0
    } as IRule);
  }
  const result = evaluateRuleSet(rules, values);
  const name = (key: string) => names[Number(key)] ?? key;
  return { ...result, unresolvedAttributes: result.unresolvedAttributes.map(name), coercionFailures: result.coercionFailures.map(name) };
}

export function matchesCondition(
  row: IConditionRow,
  context: ConditionContext | null | undefined,
  trace?: ConditionTrace,
  options: IConditionOptions = {}
): boolean {
  const result = evaluateConditionSet([row], context, { ...options, includeInactive: true });
  trace?.unresolvedAttributes.push(...result.unresolvedAttributes);
  trace?.coercionFailures.push(...result.coercionFailures);
  return result.matched;
}

export function conditionSetMatches(
  rows: readonly (IConditionRow | null | undefined)[] | null | undefined,
  context: ConditionContext | null | undefined,
  options: IConditionOptions = {}
): boolean {
  return evaluateConditionSet(rows, context, options).matched;
}

export interface IFormulaConditionEvaluation {
  matched: boolean;

  /** Why the formula could not decide, when it could not. */
  error?: IFormulaError;
}

/**
 * Evaluates a yes-or-no formula as a condition. Only a true result matches: an empty result, which a formula over an
 * empty field gives, does not, and neither does a formula that stops with an error.
 *
 * @param ast The formula.
 * @param values The record's values.
 * @param options The schema, the functions, today and the budget.
 * @returns Whether the condition holds, and the error when the formula could not decide.
 */
export function evaluateFormulaCondition(
  ast: FormulaNode,
  values: Readonly<Record<string, unknown>>,
  options: IFormulaEvaluationOptions
): IFormulaConditionEvaluation {
  const outcome = evaluateFormula(ast, values, options);

  if (outcome.ok === false) {
    return { matched: false, error: outcome.errors[0]! };
  }

  const value = outcome.value;

  if (value === null) {
    return { matched: false };
  }

  if (value.type !== 'boolean') {
    const error: IFormulaError = {
      code: FormulaErrorCode.TYPE_MISMATCH,
      message: `A condition must be a yes-or-no value, not ${describeFormulaValue(value)}.`,
      position: ast.position
    };

    return { matched: false, error };
  }

  return { matched: value.value };
}
