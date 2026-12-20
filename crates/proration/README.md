# ever-proration

Calculate credit and charge for the remaining part of a billing period. Use whole milliseconds, signed decimal strings and the host's currency precision. A change before the period uses the full duration. At the end or later the postings are zero.

```rust
use ever_proration::{RecurringChange, prorate_change};

let change = RecurringChange {
    currency: "EUR".into(),
    decimals: 2,
    previous: "120".into(),
    next: "300".into(),
    period_ms: 31 * 86_400_000,
    remaining_ms: 16 * 86_400_000,
};
let result = prorate_change(&change)?;
assert_eq!(result.credit, "61.940000");
assert_eq!(result.charge, "154.840000");
assert_eq!(result.net, "92.900000");
# Ok::<(), ever_proration::ProrationError>(())
```

The share truncates to twelve places. Each posting rounds half up and the signed net is their exact difference. Use `ProrationError::code` to distinguish invalid input from an amount overflow. The caller owns calendar, payment and posting decisions.
