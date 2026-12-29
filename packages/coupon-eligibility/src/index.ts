// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

export interface CouponTerms {
  readonly linked: boolean;
  readonly active: boolean;
  /** Inclusive opening time in epoch milliseconds. */
  readonly startsAt?: number | null;
  /** Exclusive closing time in epoch milliseconds. */
  readonly endsAt?: number | null;
  readonly usageCount: number;
  /** Zero blocks all uses. */
  readonly usageLimit?: number | null;
  /** Zero skips the customer check. */
  readonly perCustomerLimit?: number | null;
}

/** Pass a count only after reading usage for this coupon and customer. */
export type CustomerUsage = 'anonymous' | 'pending' | number;

export type CouponDecision =
  | 'ELIGIBLE'
  | 'NEEDS_CUSTOMER_COUNT'
  | 'COUPON_INVALID'
  | 'COUPON_NOT_LINKED'
  | 'COUPON_INACTIVE'
  | 'COUPON_EXPIRED'
  | 'COUPON_LIMIT_EXCEEDED'
  | 'COUPON_CUSTOMER_LIMIT_EXCEEDED';

function instant(value: number): boolean {
  return Number.isSafeInteger(value) && Math.abs(value) <= 8_640_000_000_000_000;
}

function count(value: number): boolean {
  return Number.isSafeInteger(value) && value >= 0;
}

function invalid(): never {
  throw new DomainError('COUPON_ELIGIBILITY_INVALID_INPUT', 'Expected coupon terms, an instant and customer usage');
}

/** Check one snapshot. Only ELIGIBLE passes. A pending lookup never grants a use. */
export function couponEligibility(coupon: CouponTerms | null, at: number, customer: CustomerUsage): CouponDecision {
  if (!instant(at) || (customer !== 'anonymous' && customer !== 'pending' && !count(customer))) invalid();
  if (coupon === null) return 'COUPON_INVALID';
  if (typeof coupon !== 'object' || Array.isArray(coupon)) invalid();
  const { linked, active, startsAt, endsAt, usageCount, usageLimit, perCustomerLimit } = coupon;
  if (
    typeof linked !== 'boolean' || typeof active !== 'boolean' || !count(usageCount) ||
    (startsAt != null && !instant(startsAt)) || (endsAt != null && !instant(endsAt)) ||
    (usageLimit != null && !count(usageLimit)) || (perCustomerLimit != null && !count(perCustomerLimit))
  ) invalid();

  if (!linked) return 'COUPON_NOT_LINKED';
  if (!active) return 'COUPON_INACTIVE';
  if ((startsAt != null && at < startsAt) || (endsAt != null && at >= endsAt)) return 'COUPON_EXPIRED';
  if (usageLimit != null && usageCount >= usageLimit) return 'COUPON_LIMIT_EXCEEDED';
  if (!perCustomerLimit || customer === 'anonymous') return 'ELIGIBLE';
  if (customer === 'pending') return 'NEEDS_CUSTOMER_COUNT';
  return customer >= perCustomerLimit ? 'COUPON_CUSTOMER_LIMIT_EXCEEDED' : 'ELIGIBLE';
}
