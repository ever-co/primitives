# ever-bin-capacity

Compare a signed quantity with a storage limit in another unit.

```rust
use ever_bin_capacity::{Capacity, CapacityCheck, check_bin_capacity};

let capacity = Capacity { quantity: "1", unit_declared: true };
let result = check_bin_capacity("3", Some(capacity), Some("0.5"))?;
assert!(matches!(result, CapacityCheck::Exceeded { remaining, .. } if remaining == "-0.500000"));
# Ok::<(), ever_bin_capacity::CapacityError>(())
```

The caller resolves the bin and factor. A missing capacity or an undeclared unit leaves the request unconverted. An excess is advisory. See the [contract](../../spec/bin-capacity/README.md) for input limits and rounding.
