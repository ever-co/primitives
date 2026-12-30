// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';
import { DECIMAL_STRING_PATTERN, Money } from '@ever-co/money';

const statuses = [
  'NOT_PAID',
  'AWAITING',
  'FAILED',
  'PARTIALLY_AUTHORIZED',
  'AUTHORIZED',
  'PARTIALLY_CAPTURED',
  'COMPLETED',
  'CANCELED',
] as const;

export type PaymentCollectionStatus = (typeof statuses)[number];

/** One consistent view of the collection. All four counters are cumulative. */
export interface PaymentCollectionSnapshot {
  readonly currency: string;
  readonly amount: string;
  readonly authorizedAmount: string;
  readonly capturedAmount: string;
  readonly refundedAmount: string;
  readonly canceledAmount: string;
  readonly status: PaymentCollectionStatus;
}

export type PaymentCollectionChange =
  | { readonly kind: 'AUTHORIZE' | 'CAPTURE' | 'REFUND' | 'CANCEL'; readonly amount: string }
  | { readonly kind: 'AWAIT' | 'FAIL' };

/** Apply the returned fields together only if the input snapshot is still current. */
export interface PaymentCollectionPatch {
  readonly status: PaymentCollectionStatus;
  readonly authorizedAmount?: string;
  readonly capturedAmount?: string;
  readonly refundedAmount?: string;
  readonly canceledAmount?: string;
}

function invalid(field: string): never {
  throw new DomainError('PAYMENT_COLLECTION_INVALID_INPUT', 'Invalid payment collection input', {
    field,
  });
}

function read(record: unknown, key: string): unknown {
  if (!record || typeof record !== 'object' || Array.isArray(record)) invalid(key);
  const own = Object.getOwnPropertyDescriptor(record, key);
  if (!own || !('value' in own)) invalid(key);
  return own.value;
}

function amount(record: unknown, key: string, currency: string): Money {
  const value = read(record, key);
  if (typeof value !== 'string' || !DECIMAL_STRING_PATTERN.test(value)) invalid(key);
  const money = Money.of(value, currency);
  if (money.isNegative()) invalid(key);
  return money;
}

function snapshot(input: PaymentCollectionSnapshot) {
  const currency = read(input, 'currency');
  if (typeof currency !== 'string' || !/^[A-Z]{3}$/.test(currency)) invalid('currency');
  const previous = read(input, 'status');
  const status = statuses.find((item) => item === previous);
  if (!status) invalid('status');
  const total = amount(input, 'amount', currency);
  if (!total.isPositive()) invalid('amount');
  return {
    total,
    authorized: amount(input, 'authorizedAmount', currency),
    captured: amount(input, 'capturedAmount', currency),
    refunded: amount(input, 'refundedAmount', currency),
    canceled: amount(input, 'canceledAmount', currency),
    status,
  };
}

type Balances = ReturnType<typeof snapshot>;

function active(b: Balances): boolean {
  return (
    b.authorized.isPositive() ||
    b.captured.isPositive() ||
    b.refunded.isPositive() ||
    b.canceled.isPositive()
  );
}

function derive(b: Balances): PaymentCollectionStatus {
  if (b.captured.isPositive()) {
    return b.captured.greaterThanOrEqual(b.total.subtract(b.canceled))
      ? 'COMPLETED'
      : 'PARTIALLY_CAPTURED';
  }
  if (b.canceled.greaterThanOrEqual(b.total)) return 'CANCELED';
  if (b.authorized.isPositive()) {
    return b.authorized.greaterThanOrEqual(b.total) ? 'AUTHORIZED' : 'PARTIALLY_AUTHORIZED';
  }
  return b.status === 'AWAITING' || b.status === 'FAILED' ? b.status : 'NOT_PAID';
}

/** A positive counter prevents a late session hint from replacing the amount-derived status. */
export function paymentCollectionHasActivity(input: PaymentCollectionSnapshot): boolean {
  return active(snapshot(input));
}

/** Compute the collection status from gross amounts. Refunds do not reopen captured capacity. */
export function derivePaymentCollectionStatus(
  input: PaymentCollectionSnapshot,
): PaymentCollectionStatus {
  return derive(snapshot(input));
}

function increase(current: Money, by: Money, ceiling: Money, code: string): Money {
  // Compare the remaining capacity before adding two individually valid amounts.
  if (current.greaterThan(ceiling) || by.greaterThan(ceiling.subtract(current))) {
    throw new DomainError(code, 'Payment collection limit exceeded');
  }
  return current.add(by);
}

/** Check one aggregate movement or session hint. A null result means no write. */
export function planPaymentCollectionChange(
  input: PaymentCollectionSnapshot,
  change: PaymentCollectionChange,
): PaymentCollectionPatch | null {
  const b = snapshot(input);
  const kind = read(change, 'kind');
  if (kind === 'AWAIT' || kind === 'FAIL') {
    if (Object.keys(change).some((key) => key !== 'kind')) invalid('change');
    return active(b) ? null : { status: kind === 'AWAIT' ? 'AWAITING' : 'FAILED' };
  }
  if (Object.keys(change).some((key) => key !== 'kind' && key !== 'amount')) invalid('change');
  const by = amount(change, 'amount', b.total.currency);
  switch (kind) {
    case 'AUTHORIZE':
      b.authorized = increase(b.authorized, by, b.total, 'PAYMENT_AMOUNT_EXCEEDS_AUTHORIZED');
      return { authorizedAmount: b.authorized.amount, status: derive(b) };
    case 'CAPTURE':
      b.captured = increase(b.captured, by, b.total, 'PAYMENT_OVER_CAPTURE');
      return { capturedAmount: b.captured.amount, status: derive(b) };
    case 'REFUND':
      b.refunded = increase(b.refunded, by, b.captured, 'REFUND_AMOUNT_EXCEEDS_CAPTURED');
      return { refundedAmount: b.refunded.amount, status: derive(b) };
    case 'CANCEL':
      b.canceled = increase(
        b.canceled,
        by,
        b.authorized.subtract(b.captured),
        'PAYMENT_CANCEL_EXCEEDS_AUTHORIZED',
      );
      return { canceledAmount: b.canceled.amount, status: derive(b) };
    default:
      return invalid('kind');
  }
}
