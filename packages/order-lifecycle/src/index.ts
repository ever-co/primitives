// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';
import { compareDecimalStrings, DECIMAL_SYNTAX_PATTERN, subtractDecimalStrings } from '@ever-co/money';

const states = [
  'DRAFT', 'PENDING', 'REQUIRES_ACTION', 'CONFIRMED', 'PROCESSING', 'COMPLETED', 'CANCELED', 'ARCHIVED',
] as const;
const actors = ['STAFF', 'SYSTEM', 'CUSTOMER', 'PROVIDER'] as const;
const payments = [
  'NOT_PAID', 'AWAITING', 'AUTHORIZED', 'PARTIALLY_AUTHORIZED', 'PARTIALLY_CAPTURED',
  'CAPTURED', 'PARTIALLY_REFUNDED', 'REFUNDED', 'CANCELED', 'FAILED',
] as const;
const shipments = [
  'NOT_FULFILLED', 'PARTIALLY_FULFILLED', 'FULFILLED', 'PARTIALLY_RETURNED', 'RETURNED', 'CANCELED',
] as const;

export type OrderStatus = typeof states[number];
export type OrderActor = typeof actors[number];
export type OrderPaymentStatus = typeof payments[number];
export type OrderFulfillmentStatus = typeof shipments[number];

/** The host supplies trusted facts from the same revision of the order. */
export interface OrderTransitionContext {
  readonly actor: OrderActor;
  readonly paymentStatus: OrderPaymentStatus;
  readonly fulfillmentStatus: OrderFulfillmentStatus;
  readonly hasCapture: boolean;
  readonly hasShipped: boolean;
  readonly isSettled: boolean;
  readonly hasOpenApproval: boolean;
}

export interface OrderTransition {
  readonly status: OrderStatus;
  readonly timestampField?: 'placedAt' | 'completedAt' | 'canceledAt';
}

const successors: Record<OrderStatus, readonly OrderStatus[]> = {
  DRAFT: ['DRAFT', 'PENDING', 'CANCELED'],
  PENDING: ['CONFIRMED', 'REQUIRES_ACTION', 'CANCELED'],
  REQUIRES_ACTION: ['PENDING', 'CONFIRMED', 'CANCELED'],
  CONFIRMED: ['PROCESSING', 'REQUIRES_ACTION', 'COMPLETED', 'CANCELED'],
  PROCESSING: ['REQUIRES_ACTION', 'COMPLETED', 'CANCELED'],
  COMPLETED: ['ARCHIVED'],
  CANCELED: ['ARCHIVED'],
  ARCHIVED: [],
};

function invalid(field: string): never {
  throw new DomainError('ORDER_INVALID_INPUT', 'Invalid order transition field', { field });
}

/** List structural successors in display order. A move still has to pass its guards. */
export function orderSuccessors(from: OrderStatus): readonly OrderStatus[] {
  if (!states.includes(from)) invalid('from');
  return [...successors[from]];
}

/** Return false for a denied move. Reject incomplete or unknown facts. */
export function canTransitionOrder(from: OrderStatus, to: OrderStatus, context: OrderTransitionContext): boolean {
  if (!states.includes(from)) invalid('from');
  if (!states.includes(to)) invalid('to');
  if (!context || typeof context !== 'object' || Array.isArray(context)) invalid('context');
  const { actor, paymentStatus, fulfillmentStatus, hasCapture, hasShipped, isSettled, hasOpenApproval } = context;
  if (!actors.includes(actor)) invalid('actor');
  if (!payments.includes(paymentStatus)) invalid('paymentStatus');
  if (!shipments.includes(fulfillmentStatus)) invalid('fulfillmentStatus');
  if (typeof hasCapture !== 'boolean') invalid('hasCapture');
  if (typeof hasShipped !== 'boolean') invalid('hasShipped');
  if (typeof isSettled !== 'boolean') invalid('isSettled');
  if (typeof hasOpenApproval !== 'boolean') invalid('hasOpenApproval');
  if (!successors[from].includes(to)) return false;

  switch (to) {
    case 'PENDING':
      return !hasCapture;
    case 'CONFIRMED':
      return !hasOpenApproval &&
        (paymentStatus === 'AUTHORIZED' || paymentStatus === 'CAPTURED' || paymentStatus === 'NOT_PAID');
    case 'COMPLETED':
      return isSettled;
    case 'CANCELED':
      return !hasShipped && fulfillmentStatus !== 'PARTIALLY_RETURNED' && fulfillmentStatus !== 'RETURNED';
    case 'ARCHIVED':
      return actor === 'STAFF' || actor === 'SYSTEM';
    default:
      return true;
  }
}

/** Select the field to stamp. The host owns the clock, revision check and write. */
export function planOrderTransition(
  from: OrderStatus,
  to: OrderStatus,
  context: OrderTransitionContext,
): OrderTransition {
  if (!canTransitionOrder(from, to, context)) {
    throw new DomainError('ORDER_STATUS_TRANSITION_INVALID', 'Order transition refused', { from, to });
  }
  switch (to) {
    case 'PENDING': return { status: to, timestampField: 'placedAt' };
    case 'COMPLETED': return { status: to, timestampField: 'completedAt' };
    case 'CANCELED': return { status: to, timestampField: 'canceledAt' };
    default: return { status: to };
  }
}

/** Exact payment totals and attempts from one order revision. */
export interface OrderPaymentFacts {
  readonly orderStatus: OrderStatus;
  readonly grandTotal: string;
  readonly creditTotal: string;
  readonly authorized: string;
  readonly voided: string;
  readonly captured: string;
  readonly refunded: string;
  readonly hasRequiresMoreSession: boolean;
  readonly hasPendingSession: boolean;
  readonly hasFailedAttempt: boolean;
}

/** Cumulative line quantities in a common unit from the same revision. */
export interface OrderFulfillmentFacts {
  readonly orderStatus: OrderStatus;
  readonly orderedQuantity: string;
  readonly writtenOffQuantity: string;
  readonly dismissedQuantity: string;
  readonly fulfilledQuantity: string;
  readonly receivedReturnQuantity: string;
}

// Aggregate totals can exceed a single stored amount. Match the decimal kernel's portable scale limit.
function decimal(value: string, field: string): string {
  if (typeof value !== 'string') invalid(field);
  const text = value.trim();
  const point = text.indexOf('.');
  if (!DECIMAL_SYNTAX_PATTERN.test(text) || (point !== -1 && text.length - point - 1 > 4096)) invalid(field);
  return text;
}

/** Classify payments without rounding, choosing ledger entries or changing the order. */
export function deriveOrderPaymentStatus(facts: OrderPaymentFacts): OrderPaymentStatus {
  if (!facts || typeof facts !== 'object' || Array.isArray(facts)) invalid('facts');
  const { orderStatus, hasRequiresMoreSession, hasPendingSession, hasFailedAttempt } = facts;
  if (!states.includes(orderStatus)) invalid('orderStatus');
  if (typeof hasRequiresMoreSession !== 'boolean') invalid('hasRequiresMoreSession');
  if (typeof hasPendingSession !== 'boolean') invalid('hasPendingSession');
  if (typeof hasFailedAttempt !== 'boolean') invalid('hasFailedAttempt');
  const payable = subtractDecimalStrings(decimal(facts.grandTotal, 'grandTotal'), decimal(facts.creditTotal, 'creditTotal'));
  const authorization = subtractDecimalStrings(decimal(facts.authorized, 'authorized'), decimal(facts.voided, 'voided'));
  const captured = decimal(facts.captured, 'captured');
  const refunded = decimal(facts.refunded, 'refunded');
  const captureSign = compareDecimalStrings(captured, '0');
  if (orderStatus === 'CANCELED' && captureSign === 0) return 'CANCELED';
  if (captureSign > 0) {
    if (compareDecimalStrings(refunded, captured) >= 0) return 'REFUNDED';
    if (compareDecimalStrings(refunded, '0') > 0) return 'PARTIALLY_REFUNDED';
    if (compareDecimalStrings(payable, '0') > 0) {
      return compareDecimalStrings(captured, payable) >= 0 ? 'CAPTURED' : 'PARTIALLY_CAPTURED';
    }
  }
  if (captureSign === 0) {
    const authorizationSign = compareDecimalStrings(authorization, '0');
    if (authorizationSign > 0 && compareDecimalStrings(payable, '0') > 0) {
      return compareDecimalStrings(authorization, payable) >= 0 ? 'AUTHORIZED' : 'PARTIALLY_AUTHORIZED';
    }
    if (authorizationSign === 0 && hasFailedAttempt &&
        (orderStatus === 'PENDING' || orderStatus === 'REQUIRES_ACTION')) return 'FAILED';
  }
  return hasRequiresMoreSession || hasPendingSession ? 'AWAITING' : 'NOT_PAID';
}

/** Classify fulfillment after write-offs and dismissals. A received return takes priority. */
export function deriveOrderFulfillmentStatus(facts: OrderFulfillmentFacts): OrderFulfillmentStatus {
  if (!facts || typeof facts !== 'object' || Array.isArray(facts)) invalid('facts');
  const { orderStatus } = facts;
  if (!states.includes(orderStatus)) invalid('orderStatus');
  const ordered = decimal(facts.orderedQuantity, 'orderedQuantity');
  const writtenOff = decimal(facts.writtenOffQuantity, 'writtenOffQuantity');
  const dismissed = decimal(facts.dismissedQuantity, 'dismissedQuantity');
  const fulfilled = decimal(facts.fulfilledQuantity, 'fulfilledQuantity');
  const received = decimal(facts.receivedReturnQuantity, 'receivedReturnQuantity');
  if (orderStatus === 'CANCELED') return 'CANCELED';
  const target = subtractDecimalStrings(subtractDecimalStrings(ordered, writtenOff), dismissed);
  const sign = compareDecimalStrings(target, '0');
  if (compareDecimalStrings(received, '0') > 0) {
    return sign > 0 && compareDecimalStrings(received, target) >= 0 ? 'RETURNED' : 'PARTIALLY_RETURNED';
  }
  if (sign === 0 || (sign > 0 && compareDecimalStrings(fulfilled, target) >= 0)) return 'FULFILLED';
  return compareDecimalStrings(fulfilled, '0') > 0 ? 'PARTIALLY_FULFILLED' : 'NOT_FULFILLED';
}
