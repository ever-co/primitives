# ever-price-resolver

Resolve a price for one subject in one currency at a supplied instant. The caller selects the scoped rows and supplies rules, base amounts and tax preferences. The [shared contract](../../spec/price-resolver/README.md) defines eligibility, precedence, list references and failure codes.

```rust
use ever_price_resolver::{resolve_price, Resolution};
use serde_json::json;

let request = json!({
    "currency":"USD", "at":"2026-06-15T12:00Z", "quantity":"12",
    "lists":[{"id":"summer", "type":"SALE"}],
    "candidates":[
        {"id":"default", "currency":"USD", "amount":"12.50"},
        {"id":"bulk", "currency":"USD", "amount":"10.00",
         "priceListId":"summer", "minQuantity":"10"}
    ]
});
let Resolution::Resolved(price) = resolve_price(&request, &())? else {
    panic!("expected an eligible price")
};
assert_eq!(price.price_id, "bulk");
assert_eq!(price.amount, "10.000000");
assert_eq!(price.original_amount.as_deref(), Some("12.500000"));
# Ok::<(), ever_price_resolver::PriceError>(())
```

Use decimal strings with at most six fractional places and ISO timestamps with an explicit offset. Time windows include the start and exclude the end. Quantity bands include both endpoints. The resolver preserves nanoseconds and uses exact money operations before rounding a derived price. List references may follow up to five edges. Equal prices use English collation on IDs, then UTF-16 code units to break a collation tie.

Implement `Ports` over a fixed snapshot for a single call. Return `None` for an unavailable base, no rules or an unspecified tax preference. An explicit `false` preference stops fallback. Rule decisions and bases may be requested again when resolving a referenced list. Prepare all rows and preferences before resolving. No clock, exchange rates, data store or authorization policy is built in.

Match on `Resolution` to distinguish a winner from a valid request with no eligible price. Both carry the ordered eliminations. A winner also carries computation inputs, the tax basis, matched rules and advisory notices. Notices contain stable codes and candidate IDs. The host chooses how to explain them. Use `PriceError::code` to report an invalid request.

Run `cargo test --locked -p ever-price-resolver` to replay the [shared vectors](../../spec/price-resolver/vectors) and the host integration examples.
