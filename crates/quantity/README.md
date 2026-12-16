# ever-quantity

Keep fractional input as text until its decimal scale is known. Calculate one scoped balance at a time.

```rust
use ever_quantity::{StockBalance, StockChange, available_units, from_base_units, plan_stock_changes, to_base_units};

# fn example() -> Result<(), ever_quantity::QuantityError> {
let start = StockBalance { on_hand: 5000, held: 1000, protected: 500 };
let next = plan_stock_changes(start, &[
    StockChange::Hold(to_base_units("2.25", 3)?),
    StockChange::Consume(750),
])?;
assert_eq!(from_base_units(available_units(next)?, 3)?, "1.250");
# Ok(()) }
# assert!(example().is_ok());
```

All counts must fit the [shared exact range](../../spec/quantity/README.md). Handle errors by their stable `QuantityError::code`. Validate hold ownership and expiry and commit ledger, revision and balance together in the host. A plan returns the first failure without exposing an intermediate balance.
