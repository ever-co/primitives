# ever-stock-holds

Evaluate a new stock hold against a single level. Quantities use decimal strings with up to six fractional digits.

```rust
use ever_stock_holds::{check_stock_hold, StockHoldDecision, StockHoldLevel, StockHoldStage};

let level = StockHoldLevel {
    on_hand: "10".into(), reserved: "6".into(), safety_stock: "1".into(),
    is_unlimited: false, allow_backorder: true, backorder_limit: Some("2".into()),
};
assert_eq!(check_stock_hold(Some(&level), "5", StockHoldStage::Preview, false),
    Ok(StockHoldDecision::Permitted));
```

Only the host can select the policy for negative on-hand stock. Recheck a passing preview under the database lock before writing. See the [shared contract](../../spec/stock-holds/README.md).
