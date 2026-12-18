# ever-money

Use decimal strings for amounts. The [shared specification](../../spec/money/README.md) defines the wire cases. The native API preserves the input scale of a Decimal. A Money normalizes trailing zeros and keeps the selected currency precision for rounding and minor units. `minor_units` measures the value at its own scale: a Money at the currency's scale gives the currency's minor units, while the correction from `round_to_increment` can carry a finer scale and gives units of that scale.

```rust
use ever_money::{Money, RoundingMode};

let price = Money::new("10.005", "USD")?;
let total = price.round(RoundingMode::HalfUp)?;
assert_eq!(total.minor_units()?.to_string(), "1001");
# Ok::<(), ever_money::MoneyError>(())
```

The implementation uses num-bigint for intermediate multiplication and division beyond machine integer widths. ever-errors supplies the portable error type. Input amounts accept up to 14 integer and 12 fractional digits. Lower-level decimal operations allow up to 4,096 fractional digits. Division at a requested scale truncates toward zero. Choose a rounding mode at financial boundaries. The library never performs currency exchange.
