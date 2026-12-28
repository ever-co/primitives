# ever-receipt-value

Calculate the value of one partial receipt. Pass the original posted value and the quantity previously accepted on every call.

```rust
use ever_receipt_value::{PartialReceipt, receipt_value};

let mut part = PartialReceipt {
    value: "1.00".into(),
    decimals: 2,
    quantity: "3".into(),
    received_before: "0".into(),
    received: "1".into(),
};
assert_eq!(receipt_value(&part).as_deref(), Ok("0.33"));
part.received_before = "1".into();
assert_eq!(receipt_value(&part).as_deref(), Ok("0.34"));
part.received_before = "2".into();
assert_eq!(receipt_value(&part).as_deref(), Ok("0.33"));
```

Quantities and values are unsigned decimal strings. The host chooses the source and records each increment once against its current revision. At a JSON boundary, require an object with an integer `decimals` field. Treat a malformed object or a decoding error as `RECEIPT_VALUE_INVALID_INPUT`. See the [contract](../../spec/receipt-value/README.md) for limits and examples.
