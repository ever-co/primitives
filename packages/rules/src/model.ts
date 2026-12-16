// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

export enum RuleOwnerType {
  COLLECTION = 'COLLECTION',

  PRICE_LIST = 'PRICE_LIST',

  PRICE = 'PRICE',

  PROMOTION = 'PROMOTION',

  PROMOTION_ACTION = 'PROMOTION_ACTION',

  SHIPPING_OPTION = 'SHIPPING_OPTION',

  TAX_RATE = 'TAX_RATE',

  CUSTOMER_SEGMENT = 'CUSTOMER_SEGMENT',

  PAYMENT_PROVIDER = 'PAYMENT_PROVIDER',

  FULFILLMENT_OPTION = 'FULFILLMENT_OPTION',

  STOCK_ALLOCATION = 'STOCK_ALLOCATION',

  APPROVAL_POLICY = 'APPROVAL_POLICY',

  WAREHOUSE_BIN = 'WAREHOUSE_BIN',

  SELLER = 'SELLER',

  DOCUMENT_SERIES = 'DOCUMENT_SERIES',

  DOCUMENT_RECURRENCE_SKIP = 'DOCUMENT_RECURRENCE_SKIP',

  TAX_REGIME = 'TAX_REGIME',

  TAX_ITEM_OVERRIDE = 'TAX_ITEM_OVERRIDE',

  WEBHOOK_SUBSCRIPTION = 'WEBHOOK_SUBSCRIPTION'
}

export enum RuleScope {
  ORDER = 'ORDER',

  ITEM = 'ITEM',

  SHIPPING = 'SHIPPING',

  BUY = 'BUY',

  TARGET = 'TARGET',

  CUSTOMER = 'CUSTOMER',

  REQUEST = 'REQUEST',

  CONTEXT = 'CONTEXT',

  EVENT = 'EVENT'
}

export enum RuleOperator {
  EQ = 'EQ',
  NEQ = 'NEQ',
  IN = 'IN',
  NOT_IN = 'NOT_IN',
  GT = 'GT',
  GTE = 'GTE',
  LT = 'LT',
  LTE = 'LTE',
  CONTAINS = 'CONTAINS',
  STARTS_WITH = 'STARTS_WITH',
  ENDS_WITH = 'ENDS_WITH',
  BETWEEN = 'BETWEEN',
  IS_NULL = 'IS_NULL',
  MATCHES = 'MATCHES'
}

export enum RuleValueType {
  STRING = 'STRING',
  NUMBER = 'NUMBER',
  DECIMAL = 'DECIMAL',
  BOOLEAN = 'BOOLEAN',
  DATE = 'DATE',
  ENUM = 'ENUM'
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
