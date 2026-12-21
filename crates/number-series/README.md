# ever-number-series

Plan one numbered allocation, advance or UTC reset from an explicit snapshot. The host checks scope, revision and retry identity before applying a change. Only expose the number once the dependent write and replacement have committed.

```rust
use ever_number_series::{ResetPolicy, SeriesAction, SeriesInput, plan_number_series};

let plan = plan_number_series(&SeriesInput {
    action: SeriesAction::Allocate,
    policy: ResetPolicy::Monthly,
    at: "2028-02-29T10:00:00.500Z".into(),
    next_value: 27,
    last_reset_at: None,
    step: 1,
    active: true,
    prefix: "R-".into(),
    padding: 4,
})?;
assert_eq!(plan.issued.map(|n| n.formatted), Some("R-0027".to_string()));
assert_eq!(plan.replacement.next_value, 28);
# Ok::<(), ever_number_series::SeriesError>(())
```

Serde maps named input fields and serializes the plan. Map decoding failures to `SERIES_INVALID_INPUT` at the boundary. The time crate checks Gregorian instants without reading a clock. See the [shared contract](../../spec/number-series/README.md) for all field limits and errors.
