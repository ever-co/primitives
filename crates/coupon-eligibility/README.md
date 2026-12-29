# ever-coupon-eligibility

Check a coupon against its window, total limit and per-customer limit. Supply an already scoped snapshot and an instant in epoch milliseconds. The caller handles lookup, counting and redemption.

```rust
use ever_coupon_eligibility::{CouponDecision, CouponTerms, CustomerUsage, coupon_eligibility};

let terms = CouponTerms {
    linked: true, active: true, starts_at: Some(100), ends_at: Some(200),
    usage_count: 2, usage_limit: Some(3), per_customer_limit: Some(1),
};
assert_eq!(coupon_eligibility(Some(&terms), 100, CustomerUsage::Pending),
           Ok(CouponDecision::NeedsCustomerCount));
assert_eq!(coupon_eligibility(Some(&terms), 100, CustomerUsage::Count(1)),
           Ok(CouponDecision::CouponCustomerLimitExceeded));
```

Only `Eligible` passes. A pending result requires a scoped count and a second check at the same instant. See the [shared specification](../../spec/coupon-eligibility/README.md).
