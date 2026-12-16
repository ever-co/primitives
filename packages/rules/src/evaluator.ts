// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { compareDecimalStrings, normalizeDecimalString } from '@ever-co/money';
import { RULE_MAX_MATCH_INPUT, RULE_MAX_PATTERN_LENGTH, RULE_MATCHES_PATTERN_OPTIONS, sanitizeRegExp, type PatternRejection } from '@ever-co/regex-safety';
import { type IRule, type IRuleEvaluationResult, type RuleEvaluationContext, RuleOperator, RuleValueType } from './model.js';

export interface IResolvedAttribute {
  resolved: boolean;
  value?: unknown;
}

interface IComparable {
  kind: 'decimal' | 'date' | 'boolean' | 'string';
  text: string;
  instant?: number;
}

interface IOperatorOutcome {
  matched: boolean;
  coercionFailed: boolean;
}

type RuleEvaluationTrace = Pick<IRuleEvaluationResult, 'unresolvedAttributes' | 'coercionFailures'>;

/** Traverse own properties only. A present null value differs from a missing segment. */
export function resolveAttributePath(
  context: RuleEvaluationContext | null | undefined,
  path: string
): IResolvedAttribute {
  if (!context || typeof context !== 'object' || typeof path !== 'string' || path === '') {
    return { resolved: false };
  }

  let current: unknown = context;

  for (const segment of path.split('.')) {
    if (segment === '' || current === null || current === undefined || typeof current !== 'object') {
      return { resolved: false };
    }

    if (!Object.prototype.hasOwnProperty.call(current, segment)) {
      return { resolved: false };
    }

    current = (current as Record<string, unknown>)[segment];
  }

  return { resolved: true, value: current };
}

function toComparable(value: unknown, valueType: RuleValueType): IComparable | null {
  switch (valueType) {
    case RuleValueType.NUMBER:
    case RuleValueType.DECIMAL:
      return toDecimalComparable(value);
    case RuleValueType.BOOLEAN:
      return toBooleanComparable(value);
    case RuleValueType.DATE:
      return toDateComparable(value);
    case RuleValueType.ENUM:
      return toTextComparable(value, true);
    case RuleValueType.STRING:
    default:
      return toTextComparable(value, false);
  }
}

function toDecimalComparable(value: unknown): IComparable | null {
  if (typeof value === 'bigint') {
    return { kind: 'decimal', text: value.toString() };
  }

  if (typeof value !== 'number' && typeof value !== 'string') {
    return null;
  }

  if (typeof value === 'number' && !Number.isFinite(value)) {
    return null;
  }

  try {
    return { kind: 'decimal', text: normalizeDecimalString(value) };
  } catch {
    return null;
  }
}

function toTextComparable(value: unknown, upperCase: boolean): IComparable | null {
  if (typeof value !== 'string' && typeof value !== 'number' && typeof value !== 'boolean') {
    return null;
  }

  const text = String(value).trim();

  return { kind: 'string', text: upperCase ? text.toUpperCase() : text };
}

function toBooleanComparable(value: unknown): IComparable | null {
  if (typeof value === 'boolean') {
    return { kind: 'boolean', text: value ? 'true' : 'false' };
  }

  if (value === 1 || value === '1' || value === 'true' || value === 'TRUE') {
    return { kind: 'boolean', text: 'true' };
  }

  if (value === 0 || value === '0' || value === 'false' || value === 'FALSE') {
    return { kind: 'boolean', text: 'false' };
  }

  return null;
}

function toDateComparable(value: unknown): IComparable | null {
  if (value instanceof Date) {
    const instant = value.getTime();

    return Number.isNaN(instant) ? null : { kind: 'date', text: value.toISOString(), instant };
  }

  if (typeof value === 'number') {
    return Number.isFinite(value) ? { kind: 'date', text: String(value), instant: value } : null;
  }

  if (typeof value === 'string') {
    // Zone-less timestamps otherwise depend on the machine evaluating the rule.
    if (!/^\d{4}-\d{2}-\d{2}(?:T\d{2}:\d{2}(?::\d{2}(?:\.\d{1,3})?)?(?:Z|[+-]\d{2}:\d{2}))?$/.test(value)) {
      return null;
    }
    const date = value.slice(0, 10);
    const midnight = new Date(date);
    if (!Number.isFinite(midnight.getTime()) || midnight.toISOString().slice(0, 10) !== date) {
      return null;
    }
    const instant = Date.parse(value);

    return Number.isNaN(instant) ? null : { kind: 'date', text: value, instant };
  }

  return null;
}

function toComparableList(values: readonly unknown[], valueType: RuleValueType): IComparable[] | null {
  if (!Array.isArray(values)) {
    return null;
  }

  const comparables = values
    .map((value) => toComparable(value, valueType))
    .filter((comparable): comparable is IComparable => comparable !== null);

  return comparables.length === 0 ? null : comparables;
}

function compareComparables(left: IComparable, right: IComparable): -1 | 0 | 1 | null {
  if (left.kind !== right.kind) {
    return null;
  }

  switch (left.kind) {
    case 'decimal':
      return compareDecimalStrings(left.text, right.text);
    case 'date': {
      const leftInstant = left.instant ?? 0;
      const rightInstant = right.instant ?? 0;

      if (leftInstant === rightInstant) {
        return 0;
      }

      return leftInstant < rightInstant ? -1 : 1;
    }
    case 'boolean':
    case 'string':
    default:
      if (left.text === right.text) {
        return 0;
      }

      return left.text < right.text ? -1 : 1;
  }
}

function equalsComparable(left: IComparable, right: IComparable): boolean {
  return compareComparables(left, right) === 0;
}

function isEmptyValue(attributeValue: unknown): boolean {
  if (attributeValue === null || attributeValue === undefined) {
    return true;
  }

  if (typeof attributeValue === 'string') {
    return attributeValue.length === 0;
  }

  if (Array.isArray(attributeValue)) {
    return attributeValue.length === 0;
  }

  return false;
}

function coercionFailure(): IOperatorOutcome {
  return { matched: false, coercionFailed: true };
}

function evaluateEquality(
  operator: RuleOperator,
  attributeValue: unknown,
  operand: unknown,
  valueType: RuleValueType
): IOperatorOutcome {
  const operands = toComparableList(Array.isArray(operand) ? operand : [operand], valueType);

  if (!operands) {
    return coercionFailure();
  }

  let matched: boolean;

  if (Array.isArray(attributeValue)) {
    const candidates = toComparableList(attributeValue, valueType);

    if (!candidates) {
      return coercionFailure();
    }

    matched = candidates.some((candidate) => operands.some((entry) => equalsComparable(candidate, entry)));
  } else {
    const candidate = toComparable(attributeValue, valueType);

    if (!candidate) {
      return coercionFailure();
    }

    matched = operands.some((entry) => equalsComparable(candidate, entry));
  }

  return { matched: operator === RuleOperator.NEQ || operator === RuleOperator.NOT_IN ? !matched : matched, coercionFailed: false };
}

function evaluateOrdering(
  operator: RuleOperator,
  attributeValue: unknown,
  operand: unknown,
  valueType: RuleValueType
): IOperatorOutcome {
  const candidate = toComparable(attributeValue, valueType);
  const entry = Array.isArray(operand) ? null : toComparable(operand, valueType);

  if (!candidate || !entry) {
    return coercionFailure();
  }

  const comparison = compareComparables(candidate, entry);

  if (comparison === null) {
    return coercionFailure();
  }

  switch (operator) {
    case RuleOperator.GT:
      return { matched: comparison > 0, coercionFailed: false };
    case RuleOperator.GTE:
      return { matched: comparison >= 0, coercionFailed: false };
    case RuleOperator.LT:
      return { matched: comparison < 0, coercionFailed: false };
    case RuleOperator.LTE:
    default:
      return { matched: comparison <= 0, coercionFailed: false };
  }
}

function evaluateBetween(attributeValue: unknown, operand: unknown, valueType: RuleValueType): IOperatorOutcome {
  if (!Array.isArray(operand) || operand.length !== 2) {
    return coercionFailure();
  }

  const candidate = toComparable(attributeValue, valueType);
  const low = toComparable(operand[0], valueType);
  const high = toComparable(operand[1], valueType);

  if (!candidate || !low || !high) {
    return coercionFailure();
  }

  const aboveLow = compareComparables(candidate, low);
  const belowHigh = compareComparables(candidate, high);

  if (aboveLow === null || belowHigh === null) {
    return coercionFailure();
  }

  return { matched: aboveLow >= 0 && belowHigh <= 0, coercionFailed: false };
}

function evaluateContains(attributeValue: unknown, operand: unknown, valueType: RuleValueType): IOperatorOutcome {
  const entry = Array.isArray(operand) ? null : toComparable(operand, valueType);

  if (!entry) {
    return coercionFailure();
  }

  if (typeof attributeValue === 'string') {
    return { matched: attributeValue.includes(entry.text), coercionFailed: false };
  }

  if (Array.isArray(attributeValue)) {
    const candidates = toComparableList(attributeValue, valueType);

    return candidates
      ? { matched: candidates.some((candidate) => equalsComparable(candidate, entry)), coercionFailed: false }
      : coercionFailure();
  }

  if (attributeValue !== null && typeof attributeValue === 'object') {
    const candidates = Object.values(attributeValue as Record<string, unknown>)
      .map((value) => toComparable(value, valueType))
      .filter((comparable): comparable is IComparable => comparable !== null);

    return candidates.length > 0
      ? { matched: candidates.some((candidate) => equalsComparable(candidate, entry)), coercionFailed: false }
      : coercionFailure();
  }

  return coercionFailure();
}

function evaluateAffix(operator: RuleOperator, attributeValue: unknown, operand: unknown): IOperatorOutcome {
  if (typeof attributeValue !== 'string' || typeof operand !== 'string') {
    return coercionFailure();
  }

  return {
    matched:
      operator === RuleOperator.STARTS_WITH ? attributeValue.startsWith(operand) : attributeValue.endsWith(operand),
    coercionFailed: false
  };
}

export interface RuleEvaluatorOptions {
  /** Opt in to a local diagnostic. The preview may contain author-supplied data. */
  onPatternRejection?: (event: Readonly<{ reason: PatternRejection; preview: string }>) => void;
}

const MAX_COMPILED_PATTERNS = 500;

/** Each host gets its own pattern cache and optional diagnostic sink. */
export function createRuleEvaluator({ onPatternRejection }: RuleEvaluatorOptions = {}) {
  const compiledPatterns = new Map<string, RegExp | null>();

  // Validate persisted values too. Imports and historical rows can bypass write-time checks.
  function compilePattern(pattern: string): RegExp | null {
    const cached = compiledPatterns.get(pattern);
    if (cached !== undefined) return cached;
    const verdict = sanitizeRegExp(pattern, RULE_MATCHES_PATTERN_OPTIONS);
    let compiled: RegExp | null = null;
    if (verdict.source !== undefined) {
      try {
        compiled = new RegExp(verdict.source);
      } catch {
        return null;
      }
    }
    // Never retain an arbitrarily large invalid value as a cache key.
    if (pattern.length <= RULE_MAX_PATTERN_LENGTH) {
      if (compiledPatterns.size >= MAX_COMPILED_PATTERNS) compiledPatterns.clear();
      compiledPatterns.set(pattern, compiled);
    }
    if (verdict.reason !== undefined && onPatternRejection) {
      onPatternRejection({ reason: verdict.reason, preview: pattern.slice(0, 64) });
    }
    return compiled;
  }

  function applyOperator(
    rule: Pick<IRule, 'operator' | 'value' | 'valueType'>,
    attributeValue: unknown
  ): IOperatorOutcome {
    const valueType = rule.valueType ?? RuleValueType.STRING;

    switch (rule.operator) {
      case RuleOperator.IS_NULL:
        return { matched: isEmptyValue(attributeValue), coercionFailed: false };
      case RuleOperator.EQ:
      case RuleOperator.NEQ:
      case RuleOperator.IN:
      case RuleOperator.NOT_IN:
        return evaluateEquality(rule.operator, attributeValue, rule.value, valueType);
      case RuleOperator.GT:
      case RuleOperator.GTE:
      case RuleOperator.LT:
      case RuleOperator.LTE:
        return evaluateOrdering(rule.operator, attributeValue, rule.value, valueType);
      case RuleOperator.BETWEEN:
        return evaluateBetween(attributeValue, rule.value, valueType);
      case RuleOperator.CONTAINS:
        return evaluateContains(attributeValue, rule.value, valueType);
      case RuleOperator.STARTS_WITH:
      case RuleOperator.ENDS_WITH:
        return evaluateAffix(rule.operator, attributeValue, rule.value);
      case RuleOperator.MATCHES: {
        if (typeof attributeValue !== 'string' || typeof rule.value !== 'string') {
          return coercionFailure();
        }

        if (attributeValue.length > RULE_MAX_MATCH_INPUT) {
          return coercionFailure();
        }

        const pattern = compilePattern(rule.value);

        return pattern ? { matched: pattern.test(attributeValue), coercionFailed: false } : coercionFailure();
      }
      default:
        return coercionFailure();
    }
  }

  // Unresolved paths and failed conversions must stay false under negation.
  function matchesRule(
    rule: Pick<IRule, 'attribute' | 'operator' | 'value' | 'valueType' | 'isNegated'>,
    context: RuleEvaluationContext | null | undefined,
    trace?: RuleEvaluationTrace
  ): boolean {
    const resolved = resolveAttributePath(context, rule.attribute);

    if (!resolved.resolved) {
      trace?.unresolvedAttributes.push(rule.attribute);
      return false;
    }

    const outcome = applyOperator(rule, resolved.value);

    if (outcome.coercionFailed) {
      trace?.coercionFailures.push(rule.attribute);
      return false;
    }

    return rule.isNegated === true ? !outcome.matched : outcome.matched;
  }

  function evaluateRuleSet(
    rules: readonly IRule[] | null | undefined,
    context: RuleEvaluationContext | null | undefined,
    options: { includeInactive?: boolean } = {}
  ): IRuleEvaluationResult {
    const result: IRuleEvaluationResult = {
      matched: false,
      matchedRules: [],
      failedRules: [],
      unresolvedAttributes: [],
      coercionFailures: []
    };

    const active = (rules ?? []).filter(
      (rule): rule is IRule => !!rule && (options.includeInactive === true || rule.isActive !== false)
    );

    if (active.length === 0) {
      result.matched = true;
      return result;
    }

    const groups = new Map<number, IRule[]>();

    for (const rule of active) {
      const groupIndex = Number.isFinite(rule.groupIndex) ? rule.groupIndex : 0;
      const group = groups.get(groupIndex) ?? [];

      group.push(rule);
      groups.set(groupIndex, group);
    }

    // Visit every group in order, even after a match, to keep the full trace.
    const orderedGroups = [...groups.entries()].sort(([left], [right]) => left - right);

    for (const [, group] of orderedGroups) {
      const ordered = [...group].sort((left, right) => (left.priority ?? 0) - (right.priority ?? 0));
      let groupMatched = true;

      for (const rule of ordered) {
        const matched = matchesRule(rule, context, result);
        const key = rule.id ?? rule.attribute;

        if (matched) {
          result.matchedRules.push(key);
        } else {
          result.failedRules.push(key);
          groupMatched = false;
        }
      }

      if (groupMatched) {
        result.matched = true;
      }
    }

    return result;
  }

  function ruleSetMatches(
    rules: readonly IRule[] | null | undefined,
    context: RuleEvaluationContext | null | undefined,
    options: { includeInactive?: boolean } = {}
  ): boolean {
    return evaluateRuleSet(rules, context, options).matched;
  }

  return { matchesRule, evaluateRuleSet, ruleSetMatches };
}

export const { matchesRule, evaluateRuleSet, ruleSetMatches } = createRuleEvaluator();
