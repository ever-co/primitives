# @ever-co/coupon-eligibility

Check a coupon against its window, total limit and per-customer limit. Supply an already scoped snapshot and an instant in epoch milliseconds. The caller handles lookup, counting and redemption.

```ts
import { couponEligibility } from '@ever-co/coupon-eligibility';

const terms = {
  linked: true, active: true, startsAt: 100, endsAt: 200,
  usageCount: 2, usageLimit: 3, perCustomerLimit: 1,
};
couponEligibility(terms, 100, 'pending'); // NEEDS_CUSTOMER_COUNT
couponEligibility(terms, 100, 1);         // COUPON_CUSTOMER_LIMIT_EXCEEDED
```

Use `anonymous` when no customer is present. For a known customer, start with `pending`. On `NEEDS_CUSTOMER_COUNT`, read the scoped usage and retry with that count at the same instant. Only `ELIGIBLE` passes. See the [shared specification](../../spec/coupon-eligibility/README.md).
