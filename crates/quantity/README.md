# ever-quantity

Keep fractional input as text until its decimal scale is known. Calculate one scoped balance at a time.

```rust
use ever_quantity::{StockBalance, available_units, from_base_units, plan_stock_changes, to_base_units};

# fn example() -> Result<(), ever_quantity::QuantityError> {
let start = StockBalance { on_hand: 5000, held: 1000, protected: 500 };
let next = plan_stock_changes(start, &[
    ("hold", to_base_units("2.25", 3)?),
    ("consume", 750),
])?;
assert_eq!(from_base_units(available_units(next)?, 3)?, "1.250");
# Ok(()) }
# assert!(example().is_ok());
```

Add, take away and compare the counts themselves. Arithmetic works on the same unit count `to_base_units` returns, so a reversal and a difference between two levels stay exact.

```rust
use ever_quantity::{add, compare, negate, subtract, sum};

# fn quantities() -> Result<(), ever_quantity::QuantityError> {
let on_hand = 5_000;
let sold = 1_250;
assert_eq!(compare(on_hand, sold)?, 1);
assert_eq!(subtract(on_hand, &[sold, 250])?, 3_500);
assert_eq!(sum(&[on_hand, sold])?, 6_250);
assert_eq!(negate(sold)?, -1_250);
assert_eq!(subtract(0, &[sold])?, negate(sold)?);
# Ok(()) }
# assert!(quantities().is_ok());
```

A count outside -9,007,199,254,740,991 through 9,007,199,254,740,991 is `INVALID_QUANTITY`, and a total that leaves that range is refused at the step that leaves it. An arithmetic result is a quantity, not yet a movement: `("hold", -1250)` is still `INVALID_QUANTITY`.

Every action is the pair `("hold", 20)`: the starting balance is the first stage, the pair the second. All counts must fit the [shared exact range](../../spec/quantity/README.md). Handle errors by their stable `QuantityError::code`. Validate hold ownership and expiry and commit ledger, revision and balance together in the host. A plan returns the first failure without exposing an intermediate balance.

