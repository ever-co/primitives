# API report

## dist/index.d.cts

```ts
import { ISanitizedPattern, PatternRejection, PatternRejection as PatternRejection$1, PatternSafetyOptions, RULE_MATCHES_PATTERN_OPTIONS, RULE_MAX_MATCH_INPUT, RULE_MAX_PATTERN_LENGTH, describePattern, isSafePattern, sanitizeRegExp } from "@ever-co/regex-safety";
export declare enum RuleOwnerType {
  COLLECTION = "COLLECTION",
  PRICE_LIST = "PRICE_LIST",
  PRICE = "PRICE",
  PROMOTION = "PROMOTION",
  PROMOTION_ACTION = "PROMOTION_ACTION",
  SHIPPING_OPTION = "SHIPPING_OPTION",
  TAX_RATE = "TAX_RATE",
  CUSTOMER_SEGMENT = "CUSTOMER_SEGMENT",
  PAYMENT_PROVIDER = "PAYMENT_PROVIDER",
  FULFILLMENT_OPTION = "FULFILLMENT_OPTION",
  STOCK_ALLOCATION = "STOCK_ALLOCATION",
  APPROVAL_POLICY = "APPROVAL_POLICY",
  WAREHOUSE_BIN = "WAREHOUSE_BIN",
  SELLER = "SELLER",
  DOCUMENT_SERIES = "DOCUMENT_SERIES",
  DOCUMENT_RECURRENCE_SKIP = "DOCUMENT_RECURRENCE_SKIP",
  TAX_REGIME = "TAX_REGIME",
  TAX_ITEM_OVERRIDE = "TAX_ITEM_OVERRIDE",
  WEBHOOK_SUBSCRIPTION = "WEBHOOK_SUBSCRIPTION"
}
export declare enum RuleScope {
  ORDER = "ORDER",
  ITEM = "ITEM",
  SHIPPING = "SHIPPING",
  BUY = "BUY",
  TARGET = "TARGET",
  CUSTOMER = "CUSTOMER",
  REQUEST = "REQUEST",
  CONTEXT = "CONTEXT",
  EVENT = "EVENT"
}
export declare enum RuleOperator {
  EQ = "EQ",
  NEQ = "NEQ",
  IN = "IN",
  NOT_IN = "NOT_IN",
  GT = "GT",
  GTE = "GTE",
  LT = "LT",
  LTE = "LTE",
  CONTAINS = "CONTAINS",
  STARTS_WITH = "STARTS_WITH",
  ENDS_WITH = "ENDS_WITH",
  BETWEEN = "BETWEEN",
  IS_NULL = "IS_NULL",
  MATCHES = "MATCHES"
}
export declare enum RuleValueType {
  STRING = "STRING",
  NUMBER = "NUMBER",
  DECIMAL = "DECIMAL",
  BOOLEAN = "BOOLEAN",
  DATE = "DATE",
  ENUM = "ENUM"
}
export type RuleScalar = string | number | boolean | null;
export type RuleOperand = RuleScalar | RuleScalar[];
/** Serializable condition. The host checks ownership and chooses the scoped context. */
export interface IRule {
  id?: string;
  isActive?: boolean;
  ownerType: RuleOwnerType;
  ownerId: string;
  scope: RuleScope;
  attribute: string;
  operator: RuleOperator;
  value?: RuleOperand;
  valueType: RuleValueType;
  isNegated: boolean;
  groupIndex: number;
  priority: number;
  description?: string;
}
export type RuleEvaluationContext = Record<string, unknown>;
export interface IRuleEvaluationResult {
  matched: boolean;
  matchedRules: string[];
  failedRules: string[];
  unresolvedAttributes: string[];
  coercionFailures: string[];
}
export interface IRuleCreateInput extends Partial<Omit<IRule, 'id' | 'ownerType' | 'ownerId' | 'attribute' | 'operator'>> {
  ownerType: RuleOwnerType;
  ownerId: string;
  attribute: string;
  operator: RuleOperator;
}
export declare const RULE_MAX_GROUPS = 20;
export declare const RULE_MAX_RULES_PER_GROUP = 50;
export declare enum RuleValidationCode {
  RULE_DEFINITION_INCOMPLETE = "RULE_DEFINITION_INCOMPLETE",
  RULE_OWNER_REQUIRED = "RULE_OWNER_REQUIRED",
  RULE_SCOPE_NOT_ALLOWED = "RULE_SCOPE_NOT_ALLOWED",
  RULE_OPERATOR_NOT_ALLOWED_FOR_TYPE = "RULE_OPERATOR_NOT_ALLOWED_FOR_TYPE",
  RULE_VALUE_NOT_ARRAY = "RULE_VALUE_NOT_ARRAY",
  RULE_BETWEEN_INVALID = "RULE_BETWEEN_INVALID",
  RULE_VALUE_NOT_ALLOWED = "RULE_VALUE_NOT_ALLOWED",
  RULE_REGEX_UNSAFE = "RULE_REGEX_UNSAFE",
  RULE_VALUE_TYPE_MISMATCH = "RULE_VALUE_TYPE_MISMATCH",
  RULE_ORDER_PATH_IN_CART_SCOPE = "RULE_ORDER_PATH_IN_CART_SCOPE",
  RULE_SET_TOO_COMPLEX = "RULE_SET_TOO_COMPLEX"
}
export interface IRuleValidationProblem {
  code: RuleValidationCode;
  message: string;
}
export declare function isScopeAllowedForOwnerType(ownerType: RuleOwnerType, scope: RuleScope): boolean;
export declare function isOperatorAllowedForType(operator: RuleOperator, valueType: RuleValueType): boolean;
/** Report all configuration problems in evaluation order. Ownership checks belong to the host. */
export declare function validateRuleDefinition(rule: Partial<Pick<IRule, 'ownerType' | 'ownerId' | 'scope' | 'attribute' | 'operator' | 'value' | 'valueType'>>): IRuleValidationProblem[];
/** Validate one owner's groups and per-group limits. */
export declare function validateRuleSet(rules: readonly IRule[]): IRuleValidationProblem[];
export interface IResolvedAttribute {
  resolved: boolean;
  value?: unknown;
}
type RuleEvaluationTrace = Pick<IRuleEvaluationResult, 'unresolvedAttributes' | 'coercionFailures'>;
/** Traverse own properties only. A present null value differs from a missing segment. */
export declare function resolveAttributePath(context: RuleEvaluationContext | null | undefined, path: string): IResolvedAttribute;
export interface RuleEvaluatorOptions {
  /** Opt in to a local diagnostic. The preview may contain author-supplied data. */
  onPatternRejection?: (event: Readonly<{
    reason: PatternRejection$1;
    preview: string;
  }>) => void;
}
/** Each host gets its own pattern cache and optional diagnostic sink. */
export declare function createRuleEvaluator({ onPatternRejection }?: RuleEvaluatorOptions): {
  matchesRule: (rule: Pick<IRule, "attribute" | "operator" | "value" | "valueType" | "isNegated">, context: RuleEvaluationContext | null | undefined, trace?: RuleEvaluationTrace) => boolean;
  evaluateRuleSet: (rules: readonly IRule[] | null | undefined, context: RuleEvaluationContext | null | undefined, options?: {
    includeInactive?: boolean;
  }) => IRuleEvaluationResult;
  ruleSetMatches: (rules: readonly IRule[] | null | undefined, context: RuleEvaluationContext | null | undefined, options?: {
    includeInactive?: boolean;
  }) => boolean;
};
export declare const matchesRule: (rule: Pick<IRule, "attribute" | "operator" | "value" | "valueType" | "isNegated">, context: RuleEvaluationContext | null | undefined, trace?: RuleEvaluationTrace) => boolean, evaluateRuleSet: (rules: readonly IRule[] | null | undefined, context: RuleEvaluationContext | null | undefined, options?: {
  includeInactive?: boolean;
}) => IRuleEvaluationResult, ruleSetMatches: (rules: readonly IRule[] | null | undefined, context: RuleEvaluationContext | null | undefined, options?: {
  includeInactive?: boolean;
}) => boolean;
export { type ISanitizedPattern, PatternRejection, type PatternSafetyOptions, RULE_MATCHES_PATTERN_OPTIONS, RULE_MAX_MATCH_INPUT, RULE_MAX_PATTERN_LENGTH, describePattern, isSafePattern, sanitizeRegExp };
```

## dist/index.d.ts

```ts
import { ISanitizedPattern, PatternRejection, PatternRejection as PatternRejection$1, PatternSafetyOptions, RULE_MATCHES_PATTERN_OPTIONS, RULE_MAX_MATCH_INPUT, RULE_MAX_PATTERN_LENGTH, describePattern, isSafePattern, sanitizeRegExp } from "@ever-co/regex-safety";
export declare enum RuleOwnerType {
  COLLECTION = "COLLECTION",
  PRICE_LIST = "PRICE_LIST",
  PRICE = "PRICE",
  PROMOTION = "PROMOTION",
  PROMOTION_ACTION = "PROMOTION_ACTION",
  SHIPPING_OPTION = "SHIPPING_OPTION",
  TAX_RATE = "TAX_RATE",
  CUSTOMER_SEGMENT = "CUSTOMER_SEGMENT",
  PAYMENT_PROVIDER = "PAYMENT_PROVIDER",
  FULFILLMENT_OPTION = "FULFILLMENT_OPTION",
  STOCK_ALLOCATION = "STOCK_ALLOCATION",
  APPROVAL_POLICY = "APPROVAL_POLICY",
  WAREHOUSE_BIN = "WAREHOUSE_BIN",
  SELLER = "SELLER",
  DOCUMENT_SERIES = "DOCUMENT_SERIES",
  DOCUMENT_RECURRENCE_SKIP = "DOCUMENT_RECURRENCE_SKIP",
  TAX_REGIME = "TAX_REGIME",
  TAX_ITEM_OVERRIDE = "TAX_ITEM_OVERRIDE",
  WEBHOOK_SUBSCRIPTION = "WEBHOOK_SUBSCRIPTION"
}
export declare enum RuleScope {
  ORDER = "ORDER",
  ITEM = "ITEM",
  SHIPPING = "SHIPPING",
  BUY = "BUY",
  TARGET = "TARGET",
  CUSTOMER = "CUSTOMER",
  REQUEST = "REQUEST",
  CONTEXT = "CONTEXT",
  EVENT = "EVENT"
}
export declare enum RuleOperator {
  EQ = "EQ",
  NEQ = "NEQ",
  IN = "IN",
  NOT_IN = "NOT_IN",
  GT = "GT",
  GTE = "GTE",
  LT = "LT",
  LTE = "LTE",
  CONTAINS = "CONTAINS",
  STARTS_WITH = "STARTS_WITH",
  ENDS_WITH = "ENDS_WITH",
  BETWEEN = "BETWEEN",
  IS_NULL = "IS_NULL",
  MATCHES = "MATCHES"
}
export declare enum RuleValueType {
  STRING = "STRING",
  NUMBER = "NUMBER",
  DECIMAL = "DECIMAL",
  BOOLEAN = "BOOLEAN",
  DATE = "DATE",
  ENUM = "ENUM"
}
export type RuleScalar = string | number | boolean | null;
export type RuleOperand = RuleScalar | RuleScalar[];
/** Serializable condition. The host checks ownership and chooses the scoped context. */
export interface IRule {
  id?: string;
  isActive?: boolean;
  ownerType: RuleOwnerType;
  ownerId: string;
  scope: RuleScope;
  attribute: string;
  operator: RuleOperator;
  value?: RuleOperand;
  valueType: RuleValueType;
  isNegated: boolean;
  groupIndex: number;
  priority: number;
  description?: string;
}
export type RuleEvaluationContext = Record<string, unknown>;
export interface IRuleEvaluationResult {
  matched: boolean;
  matchedRules: string[];
  failedRules: string[];
  unresolvedAttributes: string[];
  coercionFailures: string[];
}
export interface IRuleCreateInput extends Partial<Omit<IRule, 'id' | 'ownerType' | 'ownerId' | 'attribute' | 'operator'>> {
  ownerType: RuleOwnerType;
  ownerId: string;
  attribute: string;
  operator: RuleOperator;
}
export declare const RULE_MAX_GROUPS = 20;
export declare const RULE_MAX_RULES_PER_GROUP = 50;
export declare enum RuleValidationCode {
  RULE_DEFINITION_INCOMPLETE = "RULE_DEFINITION_INCOMPLETE",
  RULE_OWNER_REQUIRED = "RULE_OWNER_REQUIRED",
  RULE_SCOPE_NOT_ALLOWED = "RULE_SCOPE_NOT_ALLOWED",
  RULE_OPERATOR_NOT_ALLOWED_FOR_TYPE = "RULE_OPERATOR_NOT_ALLOWED_FOR_TYPE",
  RULE_VALUE_NOT_ARRAY = "RULE_VALUE_NOT_ARRAY",
  RULE_BETWEEN_INVALID = "RULE_BETWEEN_INVALID",
  RULE_VALUE_NOT_ALLOWED = "RULE_VALUE_NOT_ALLOWED",
  RULE_REGEX_UNSAFE = "RULE_REGEX_UNSAFE",
  RULE_VALUE_TYPE_MISMATCH = "RULE_VALUE_TYPE_MISMATCH",
  RULE_ORDER_PATH_IN_CART_SCOPE = "RULE_ORDER_PATH_IN_CART_SCOPE",
  RULE_SET_TOO_COMPLEX = "RULE_SET_TOO_COMPLEX"
}
export interface IRuleValidationProblem {
  code: RuleValidationCode;
  message: string;
}
export declare function isScopeAllowedForOwnerType(ownerType: RuleOwnerType, scope: RuleScope): boolean;
export declare function isOperatorAllowedForType(operator: RuleOperator, valueType: RuleValueType): boolean;
/** Report all configuration problems in evaluation order. Ownership checks belong to the host. */
export declare function validateRuleDefinition(rule: Partial<Pick<IRule, 'ownerType' | 'ownerId' | 'scope' | 'attribute' | 'operator' | 'value' | 'valueType'>>): IRuleValidationProblem[];
/** Validate one owner's groups and per-group limits. */
export declare function validateRuleSet(rules: readonly IRule[]): IRuleValidationProblem[];
export interface IResolvedAttribute {
  resolved: boolean;
  value?: unknown;
}
type RuleEvaluationTrace = Pick<IRuleEvaluationResult, 'unresolvedAttributes' | 'coercionFailures'>;
/** Traverse own properties only. A present null value differs from a missing segment. */
export declare function resolveAttributePath(context: RuleEvaluationContext | null | undefined, path: string): IResolvedAttribute;
export interface RuleEvaluatorOptions {
  /** Opt in to a local diagnostic. The preview may contain author-supplied data. */
  onPatternRejection?: (event: Readonly<{
    reason: PatternRejection$1;
    preview: string;
  }>) => void;
}
/** Each host gets its own pattern cache and optional diagnostic sink. */
export declare function createRuleEvaluator({ onPatternRejection }?: RuleEvaluatorOptions): {
  matchesRule: (rule: Pick<IRule, "attribute" | "operator" | "value" | "valueType" | "isNegated">, context: RuleEvaluationContext | null | undefined, trace?: RuleEvaluationTrace) => boolean;
  evaluateRuleSet: (rules: readonly IRule[] | null | undefined, context: RuleEvaluationContext | null | undefined, options?: {
    includeInactive?: boolean;
  }) => IRuleEvaluationResult;
  ruleSetMatches: (rules: readonly IRule[] | null | undefined, context: RuleEvaluationContext | null | undefined, options?: {
    includeInactive?: boolean;
  }) => boolean;
};
export declare const matchesRule: (rule: Pick<IRule, "attribute" | "operator" | "value" | "valueType" | "isNegated">, context: RuleEvaluationContext | null | undefined, trace?: RuleEvaluationTrace) => boolean, evaluateRuleSet: (rules: readonly IRule[] | null | undefined, context: RuleEvaluationContext | null | undefined, options?: {
  includeInactive?: boolean;
}) => IRuleEvaluationResult, ruleSetMatches: (rules: readonly IRule[] | null | undefined, context: RuleEvaluationContext | null | undefined, options?: {
  includeInactive?: boolean;
}) => boolean;
export { type ISanitizedPattern, PatternRejection, type PatternSafetyOptions, RULE_MATCHES_PATTERN_OPTIONS, RULE_MAX_MATCH_INPUT, RULE_MAX_PATTERN_LENGTH, describePattern, isSafePattern, sanitizeRegExp };
```
