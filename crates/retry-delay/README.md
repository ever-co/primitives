# ever-retry-delay

Calculate the delay after a failed attempt from a borrowed schedule. Supply any jitter sample explicitly. `Ok(None)` means that no attempts remain. `Ok(Some(0))` allows an immediate retry.

```rust
use ever_retry_delay::{RetryPlan, RetryJitter, retry_delay_ms};

let plan = RetryPlan { max_attempts: 4, delays_ms: &[1000, 5000] };
let spread = RetryJitter { fraction: 0.2, sample: 0.75 };
assert_eq!(retry_delay_ms(&plan, 2, Some(spread)), Ok(Some(5500)));
assert_eq!(retry_delay_ms(&plan, 3, None), Ok(Some(5000)));
assert_eq!(retry_delay_ms(&plan, 4, None), Ok(None));
```

The host handles failure classification, time and queue ownership. See the [shared contract](../../spec/retry-delay/README.md) for input limits and errors.
