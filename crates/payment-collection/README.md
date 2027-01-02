# ever-payment-collection

Plan one exact change to a payment collection in a single currency.
The caller supplies a consistent snapshot and owns authorization of individual payments,
concurrency control, storage and timestamps. Apply a patch only while the snapshot is current.
A late session hint returns `None` if any counter has moved.

```rust
use ever_payment_collection::{
    PaymentCollectionSnapshot, PaymentCollectionChange, PaymentCollectionStatus,
    plan_payment_collection_change,
};

let collection = PaymentCollectionSnapshot {
    currency: "USD".into(), amount: "12".into(), authorized_amount: "12".into(),
    captured_amount: "10".into(), refunded_amount: "0".into(), canceled_amount: "0".into(),
    status: PaymentCollectionStatus::PartiallyCaptured,
};
let change = PaymentCollectionChange::Cancel { amount: "2.00".into() };
let patch = plan_payment_collection_change(&collection, &change)?.ok_or("missing patch")?;
assert_eq!(patch.status, PaymentCollectionStatus::Completed);
assert_eq!(patch.canceled_amount.as_deref(), Some("2"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

See the [shared contract](../../spec/payment-collection/README.md) for movement limits and errors.
