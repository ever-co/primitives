# ever-cart-totals

Calculate a cart from priced lines, allocations, payments and supplied taxes in one currency. This private crate implements the [shared rules](../../spec/cart-totals/README.md). Provide plain decimal strings and a currency precision from zero through six. All posted amounts have six fractional digits.

```rust
use ever_cart_totals::{CartTotalsInput, assert_cart_totals, calculate_cart_totals};

let input: CartTotalsInput = serde_json::from_str(r#"{
    "currency": "USD", "currencyDecimals": 2,
    "lines": [{"id":"a", "quantity":"1.5", "unitPrice":"19.99", "isTaxInclusive":false}],
    "lineTaxLines": [], "lineAdjustments": [],
    "shippingMethods": [], "shippingTaxLines": [], "shippingAdjustments": [],
    "transactions": [{"type":"CAPTURE", "amount":"10"}]
}"#)?;
let result = calculate_cart_totals(&input)?;
assert_cart_totals(&result)?;
assert_eq!(result.grand_total, "29.990000");
assert_eq!(result.outstanding_total.as_deref(), Some("19.990000"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

Include transactions or credits to request the balance. An empty list still requests it. Omit optional fields when absent. Supply named objects and an integer for currencyDecimals. Reject malformed wire data at deserialization. Use TotalsError::code for domain refusals. The host resolves owner scope and authorization before invoking the calculator.
