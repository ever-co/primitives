# ever-return-receipts

Plan one delivery using the complete return and its current counts. The request and both counts use decimal strings with at most six fractional digits. Damaged goods count toward the request. The caller handles storage, version checks and restocking.

```rust
use ever_return_receipts::{ReturnCounts, ReturnLine, ReturnReceiptInput, plan_return_receipt};

let input = ReturnReceiptInput {
    lines: vec![ReturnLine {
        id: "a".into(), requested: "3".into(), received: "1".into(), damaged: "0".into(),
    }],
    deliveries: vec![ReturnCounts {
        id: "a".into(), received: "1.5".into(), damaged: "0.5".into(),
    }],
};
let plan = plan_return_receipt(&input)?;
assert_eq!(plan.accounted, "3.000000");
assert_eq!(plan.outstanding, "0.000000");
# Ok::<(), ever_return_receipts::ReceiptError>(())
```

See the [shared contract](../../spec/return-receipts/README.md) for refusal codes and examples.
