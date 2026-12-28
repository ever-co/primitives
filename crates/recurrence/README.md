# ever-recurrence

Calculate dates in a business calendar. Supply a day in the relevant time zone, independent of the computer's local date.

```rust
use ever_recurrence::{Calendar, Rule};
use serde_json::json;

# fn example() -> Result<(),Box<dyn std::error::Error>> {
let rule: Rule = serde_json::from_value(json!({
    "frequency":"MONTHLY", "startOn":"2024-01-31"
}))?;
let calendar = Calendar::new(&rule)?;
assert_eq!(calendar.next_occurrences("2024-01-31", 2)?, ["2024-02-29","2024-03-31"]);
assert_eq!(calendar.period_at(0)?.run_day, "2024-02-29");
# Ok(()) }
# assert!(example().is_ok());
```

See the [shared calendar contract](../../spec/recurrence/README.md) for anchors, bounds and period semantics. The `time` crate provides checked Gregorian dates. Serde maps the wire rule to a typed value. Use `Calendar::iterate` to stream inclusive ranges over 10,000 days. Handle errors using `RecurrenceError::code`. The host chooses holidays, authorizes work and records claims.

## Selected days

```rust
use ever_recurrence::{Calendar, Rule};
use serde_json::json;

# fn example() -> Result<(),Box<dyn std::error::Error>> {
let rule: Rule = serde_json::from_value(json!({
    "frequency":"MONTHLY", "startOn":"2025-01-01",
    "weekdayOfMonth":{"weekday":"FRIDAY", "position":5},
    "skipDates":["2025-05-30"], "maxOccurrences":3
}))?;
let calendar = Calendar::new(&rule)?;
assert_eq!(calendar.occurrence_at(1)?.as_deref(), Some("2025-05-30"));
assert_eq!(calendar.next_occurrences("2025-01-01", 3)?, ["2025-01-31", "2025-08-29"]);
# Ok(()) }
# assert!(example().is_ok());
```

## Upgrading from 0.1

Existing serialized rules without extensions keep their behavior. Upgrade every reader before writing new fields. For Rust struct literals, supply `None` for `weekdays`, `start_week_on`, `weekday_of_month`, `skip_missing_day` and `skip_dates` to retain the original defaults. A compiled calendar now owns selected days and exclusions. Borrow it or call `clone()` where code previously relied on `Copy`.
