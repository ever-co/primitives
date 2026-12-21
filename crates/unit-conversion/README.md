# ever-unit-conversion

Convert signed quantities between units using exact decimal text. Factors state how many reference units each unit contains. Resolve factors in the same family before calling.

```rust
use ever_unit_conversion::{UnitConversion, convert_units};

let cartons = convert_units("7", "1", "12", 6)?;
assert_eq!(cartons, UnitConversion {
    value: "0.583333".to_owned(),
    exceeds_input_width: false,
});
# Ok::<(), ever_unit_conversion::ConversionError>(())
```

Check the output flag and the receiving column's limits before storage. See the [shared contract](../../spec/unit-conversion/README.md) for accepted formats, target rounding and errors.
