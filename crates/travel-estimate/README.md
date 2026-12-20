# ever-travel-estimate

Estimate a duration from an integer distance in millimetres and an explicit policy. All policy fields use unsigned 32-bit integers. The result is a whole number of seconds.

```rust
use ever_travel_estimate::{EstimateError, TravelPolicy};

let policy = TravelPolicy {
    speed_meters_per_hour: 10_000,
    detour_permille: 1300,
    min_seconds: 60,
    max_seconds: 86_400,
};
assert_eq!(policy.estimate_seconds(750_000)?, 351);
assert_eq!(policy.estimate_seconds(0)?, 60);
assert_eq!(policy.estimate_seconds(1 << 53), Err(EstimateError::InvalidDistance));
# Ok::<(), EstimateError>(())
```

The [shared contract](../../spec/travel-estimate/README.md) defines input limits and rounding. The calculation returns `InvalidPolicy` for zero speed, a zero multiplier or reversed bounds. The caller handles missing measurements.
