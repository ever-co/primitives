# API report

## dist/index.d.cts

```ts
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
export type CouponDecision = 'ELIGIBLE' | 'NEEDS_CUSTOMER_COUNT' | 'COUPON_INVALID' | 'COUPON_NOT_LINKED' | 'COUPON_INACTIVE' | 'COUPON_EXPIRED' | 'COUPON_LIMIT_EXCEEDED' | 'COUPON_CUSTOMER_LIMIT_EXCEEDED';
/** Check one snapshot. Only ELIGIBLE passes. A pending lookup never grants a use. */
export declare function couponEligibility(coupon: CouponTerms | null, at: number, customer: CustomerUsage): CouponDecision;
```

## dist/index.d.ts

```ts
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
export type CouponDecision = 'ELIGIBLE' | 'NEEDS_CUSTOMER_COUNT' | 'COUPON_INVALID' | 'COUPON_NOT_LINKED' | 'COUPON_INACTIVE' | 'COUPON_EXPIRED' | 'COUPON_LIMIT_EXCEEDED' | 'COUPON_CUSTOMER_LIMIT_EXCEEDED';
/** Check one snapshot. Only ELIGIBLE passes. A pending lookup never grants a use. */
export declare function couponEligibility(coupon: CouponTerms | null, at: number, customer: CustomerUsage): CouponDecision;
```
