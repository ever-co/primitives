// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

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
