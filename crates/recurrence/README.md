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
