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

Apply the signed quantity change only after authorization. Keep the returned text exact when recording a movement.

```rust
use ever_stock_holds::{adjust_reserved_stock, ReservedStockError};

let held = adjust_reserved_stock("0.1", "0.2")?;
assert_eq!(held, "0.300000");
assert_eq!(adjust_reserved_stock(&held, "-0.2")?, "0.100000");
# Ok::<(), ReservedStockError>(())
```

The adjustment checks the aggregate range even for unlimited supply. The host verifies the individual hold, prevents duplicate releases and writes the movement and balance together.
