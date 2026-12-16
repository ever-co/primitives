// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { type IRule, RuleOperator, RuleOwnerType, RuleScope, RuleValueType } from './model.js';
import { RULE_MATCHES_PATTERN_OPTIONS, RULE_MAX_PATTERN_LENGTH, describePattern } from '@ever-co/regex-safety';
import { compareDecimalStrings, isValidDecimalString } from '@ever-co/money';

export const RULE_MAX_GROUPS = 20;

export const RULE_MAX_RULES_PER_GROUP = 50;

export {
  RULE_MATCHES_PATTERN_OPTIONS,
  RULE_MAX_PATTERN_LENGTH,
  describePattern,
  isSafePattern,
  sanitizeRegExp
} from '@ever-co/regex-safety';
export type { ISanitizedPattern, PatternSafetyOptions } from '@ever-co/regex-safety';

export enum RuleValidationCode {
  RULE_DEFINITION_INCOMPLETE = 'RULE_DEFINITION_INCOMPLETE',
  RULE_OWNER_REQUIRED = 'RULE_OWNER_REQUIRED',
  RULE_SCOPE_NOT_ALLOWED = 'RULE_SCOPE_NOT_ALLOWED',
  RULE_OPERATOR_NOT_ALLOWED_FOR_TYPE = 'RULE_OPERATOR_NOT_ALLOWED_FOR_TYPE',
  RULE_VALUE_NOT_ARRAY = 'RULE_VALUE_NOT_ARRAY',
  RULE_BETWEEN_INVALID = 'RULE_BETWEEN_INVALID',
  RULE_VALUE_NOT_ALLOWED = 'RULE_VALUE_NOT_ALLOWED',
  RULE_REGEX_UNSAFE = 'RULE_REGEX_UNSAFE',
  RULE_VALUE_TYPE_MISMATCH = 'RULE_VALUE_TYPE_MISMATCH',
  RULE_ORDER_PATH_IN_CART_SCOPE = 'RULE_ORDER_PATH_IN_CART_SCOPE',
  RULE_SET_TOO_COMPLEX = 'RULE_SET_TOO_COMPLEX'
}

export interface IRuleValidationProblem {
  code: RuleValidationCode;
  message: string;
}

const ALLOWED_SCOPES: Record<RuleOwnerType, readonly RuleScope[]> = {
  [RuleOwnerType.COLLECTION]: [RuleScope.ORDER, RuleScope.ITEM, RuleScope.CUSTOMER, RuleScope.CONTEXT],
  [RuleOwnerType.PRICE_LIST]: [RuleScope.CONTEXT, RuleScope.CUSTOMER, RuleScope.ITEM],
  [RuleOwnerType.PRICE]: [RuleScope.CONTEXT, RuleScope.ITEM],
  [RuleOwnerType.PROMOTION]: [RuleScope.ORDER, RuleScope.ITEM, RuleScope.SHIPPING, RuleScope.CUSTOMER],
  [RuleOwnerType.PROMOTION_ACTION]: [RuleScope.BUY, RuleScope.TARGET],
  [RuleOwnerType.SHIPPING_OPTION]: [RuleScope.ORDER, RuleScope.ITEM],
  [RuleOwnerType.TAX_RATE]: [RuleScope.ITEM, RuleScope.SHIPPING, RuleScope.CUSTOMER],
  [RuleOwnerType.CUSTOMER_SEGMENT]: [RuleScope.CUSTOMER, RuleScope.ORDER, RuleScope.ITEM, RuleScope.CONTEXT],
  [RuleOwnerType.PAYMENT_PROVIDER]: [RuleScope.ORDER, RuleScope.CUSTOMER],
  [RuleOwnerType.FULFILLMENT_OPTION]: [RuleScope.ORDER, RuleScope.ITEM],
  [RuleOwnerType.STOCK_ALLOCATION]: [RuleScope.ORDER, RuleScope.ITEM],
  [RuleOwnerType.APPROVAL_POLICY]: [
    RuleScope.REQUEST,
    RuleScope.ORDER,
    RuleScope.ITEM,
    RuleScope.CUSTOMER,
    RuleScope.CONTEXT
  ],
  [RuleOwnerType.WAREHOUSE_BIN]: [RuleScope.ITEM, RuleScope.ORDER, RuleScope.CONTEXT],
  [RuleOwnerType.SELLER]: [RuleScope.CONTEXT, RuleScope.ITEM, RuleScope.ORDER],
  [RuleOwnerType.DOCUMENT_SERIES]: [RuleScope.ORDER, RuleScope.CUSTOMER, RuleScope.CONTEXT],
  [RuleOwnerType.DOCUMENT_RECURRENCE_SKIP]: [RuleScope.ORDER, RuleScope.CUSTOMER, RuleScope.CONTEXT],
  [RuleOwnerType.TAX_REGIME]: [
    RuleScope.ORDER,
    RuleScope.ITEM,
    RuleScope.SHIPPING,
    RuleScope.CUSTOMER,
    RuleScope.CONTEXT
  ],
  [RuleOwnerType.TAX_ITEM_OVERRIDE]: [RuleScope.ORDER, RuleScope.SHIPPING],
  [RuleOwnerType.WEBHOOK_SUBSCRIPTION]: [RuleScope.EVENT]
};

const ALLOWED_OPERATORS: Record<RuleValueType, readonly RuleOperator[]> = {
  [RuleValueType.STRING]: [
    RuleOperator.EQ,
    RuleOperator.NEQ,
    RuleOperator.IN,
    RuleOperator.NOT_IN,
    RuleOperator.CONTAINS,
    RuleOperator.STARTS_WITH,
    RuleOperator.ENDS_WITH,
    RuleOperator.MATCHES,
    RuleOperator.IS_NULL
  ],
  [RuleValueType.ENUM]: [
    RuleOperator.EQ,
    RuleOperator.NEQ,
    RuleOperator.IN,
    RuleOperator.NOT_IN,
    RuleOperator.IS_NULL
  ],
  [RuleValueType.NUMBER]: [
    RuleOperator.EQ,
    RuleOperator.NEQ,
    RuleOperator.IN,
    RuleOperator.NOT_IN,
    RuleOperator.GT,
    RuleOperator.GTE,
    RuleOperator.LT,
    RuleOperator.LTE,
    RuleOperator.BETWEEN,
    RuleOperator.IS_NULL
  ],
  [RuleValueType.DECIMAL]: [
    RuleOperator.EQ,
    RuleOperator.NEQ,
    RuleOperator.IN,
    RuleOperator.NOT_IN,
    RuleOperator.GT,
    RuleOperator.GTE,
    RuleOperator.LT,
    RuleOperator.LTE,
    RuleOperator.BETWEEN,
    RuleOperator.IS_NULL
  ],
  [RuleValueType.DATE]: [
    RuleOperator.EQ,
    RuleOperator.NEQ,
    RuleOperator.IN,
    RuleOperator.NOT_IN,
    RuleOperator.GT,
    RuleOperator.GTE,
    RuleOperator.LT,
    RuleOperator.LTE,
    RuleOperator.BETWEEN,
    RuleOperator.IS_NULL
  ],
  [RuleValueType.BOOLEAN]: [
    RuleOperator.EQ,
    RuleOperator.NEQ,
    RuleOperator.IN,
    RuleOperator.NOT_IN,
    RuleOperator.IS_NULL
  ]
};

export function isScopeAllowedForOwnerType(ownerType: RuleOwnerType, scope: RuleScope): boolean {
  return Object.hasOwn(ALLOWED_SCOPES, ownerType) && ALLOWED_SCOPES[ownerType].includes(scope);
}

export function isOperatorAllowedForType(operator: RuleOperator, valueType: RuleValueType): boolean {
  return Object.hasOwn(ALLOWED_OPERATORS, valueType) && ALLOWED_OPERATORS[valueType].includes(operator);
}

/** Report all configuration problems in evaluation order. Ownership checks belong to the host. */
export function validateRuleDefinition(
  rule: Partial<Pick<IRule, 'ownerType' | 'ownerId' | 'scope' | 'attribute' | 'operator' | 'value' | 'valueType'>>
): IRuleValidationProblem[] {
  const problems: IRuleValidationProblem[] = [];
  const valueType = rule.valueType ?? RuleValueType.STRING;
  const operator = rule.operator;

  if (!rule.ownerType || !rule.ownerId) {
    problems.push({
      code: RuleValidationCode.RULE_OWNER_REQUIRED,
      message: 'A rule must state the owner type and the owning row it belongs to.'
    });
  } else if (rule.scope && !isScopeAllowedForOwnerType(rule.ownerType, rule.scope)) {
    problems.push({
      code: RuleValidationCode.RULE_SCOPE_NOT_ALLOWED,
      message: `A ${rule.ownerType} rule cannot be evaluated in the ${rule.scope} scope.`
    });
  }

  if (!rule.attribute || typeof rule.attribute !== 'string') {
    problems.push({
      code: RuleValidationCode.RULE_DEFINITION_INCOMPLETE,
      message: 'A rule must name the attribute it reads.'
    });
  }

  if (!operator) {
    problems.push({
      code: RuleValidationCode.RULE_DEFINITION_INCOMPLETE,
      message: 'A rule must state the operator it applies.'
    });

    return problems;
  }

  if (!isOperatorAllowedForType(operator, valueType)) {
    problems.push({
      code: RuleValidationCode.RULE_OPERATOR_NOT_ALLOWED_FOR_TYPE,
      message: `The ${operator} operator cannot be applied to a ${valueType} attribute.`
    });
  }

  if ((rule.scope === RuleScope.BUY || rule.scope === RuleScope.TARGET) && typeof rule.attribute === 'string') {
    if (rule.attribute.startsWith('order.') || rule.attribute.startsWith('commerce_cart.')) {
      problems.push({
        code: RuleValidationCode.RULE_ORDER_PATH_IN_CART_SCOPE,
        message: `A ${rule.scope} rule is evaluated per candidate item and cannot read ${rule.attribute}.`
      });
    }
  }

  switch (operator) {
    case RuleOperator.IN:
    case RuleOperator.NOT_IN:
      if (!Array.isArray(rule.value) || rule.value.length === 0) {
        problems.push({
          code: RuleValidationCode.RULE_VALUE_NOT_ARRAY,
          message: `The ${operator} operator needs a non-empty array of values.`
        });
      }
      break;
    case RuleOperator.BETWEEN: {
      if (!Array.isArray(rule.value) || rule.value.length !== 2) {
        problems.push({
          code: RuleValidationCode.RULE_BETWEEN_INVALID,
          message: 'The BETWEEN operator needs exactly two bounds.'
        });
        break;
      }

      const [low, high] = rule.value;

      if (isDecimalOperand(low) && isDecimalOperand(high) && compareDecimalStrings(String(low), String(high)) > 0) {
        problems.push({
          code: RuleValidationCode.RULE_BETWEEN_INVALID,
          message: `The BETWEEN bounds are reversed: ${String(low)} is above ${String(high)}.`
        });
      }

      if ((valueType === RuleValueType.NUMBER || valueType === RuleValueType.DECIMAL) && (!isDecimalOperand(low) || !isDecimalOperand(high))) {
        problems.push({
          code: RuleValidationCode.RULE_VALUE_TYPE_MISMATCH,
          message: 'A numeric BETWEEN needs two exact decimal bounds.'
        });
      }
      break;
    }
    case RuleOperator.IS_NULL:
      if (rule.value !== null && rule.value !== undefined) {
        problems.push({
          code: RuleValidationCode.RULE_VALUE_NOT_ALLOWED,
          message: 'The IS_NULL operator takes no value.'
        });
      }
      break;
    case RuleOperator.MATCHES: {
      if (typeof rule.value !== 'string') {
        problems.push({
          code: RuleValidationCode.RULE_REGEX_UNSAFE,
          message: `The MATCHES pattern must be text, at most ${RULE_MAX_PATTERN_LENGTH} characters, and must pass structural checks.`
        });
        break;
      }

      const verdict = describePattern(rule.value, RULE_MATCHES_PATTERN_OPTIONS);

      if (!verdict.safe) {
        problems.push({
          code: RuleValidationCode.RULE_REGEX_UNSAFE,
          message:
            verdict.detail ??
            `The MATCHES pattern must compile, be at most ${RULE_MAX_PATTERN_LENGTH} characters, and pass structural checks.`
        });
      }

      break;
    }
    default:
      if (valueType === RuleValueType.DECIMAL && !Array.isArray(rule.value) && !isDecimalOperand(rule.value)) {
        problems.push({
          code: RuleValidationCode.RULE_VALUE_TYPE_MISMATCH,
          message: 'A DECIMAL operand must be an exact decimal value.'
        });
      }
      break;
  }

  return problems;
}

/** Validate one owner's groups and per-group limits. */
export function validateRuleSet(rules: readonly IRule[]): IRuleValidationProblem[] {
  const problems: IRuleValidationProblem[] = [];
  const groups = new Map<number, number>();

  for (const rule of rules) {
    problems.push(...validateRuleDefinition(rule));

    const groupIndex = Number.isFinite(rule?.groupIndex) ? rule.groupIndex : 0;
    groups.set(groupIndex, (groups.get(groupIndex) ?? 0) + 1);
  }

  if (groups.size > RULE_MAX_GROUPS) {
    problems.push({
      code: RuleValidationCode.RULE_SET_TOO_COMPLEX,
      message: `A rule set holds at most ${RULE_MAX_GROUPS} groups; this one declares ${groups.size}.`
    });
  }

  for (const [groupIndex, count] of groups) {
    if (count > RULE_MAX_RULES_PER_GROUP) {
      problems.push({
        code: RuleValidationCode.RULE_SET_TOO_COMPLEX,
        message: `Group ${groupIndex} holds at most ${RULE_MAX_RULES_PER_GROUP} rules; it declares ${count}.`
      });
    }
  }

  return problems;
}

function isDecimalOperand(value: unknown): boolean {
  if (typeof value === 'number') {
    // The decimal comparator accepts plain decimal text. Numeric exponent
    // notation cannot enter it without a lossy normalization.
    return Number.isFinite(value) && !/[eE]/.test(String(value));
  }

  return isValidDecimalString(value);
}
