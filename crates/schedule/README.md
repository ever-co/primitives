# ever-schedule

Determine when a five-field cron expression should fire. The host supplies the anchor, optional current instant, end and occurrence limits. A rule host can provide additional recurrence dialects.

```rust
use ever_schedule::{Cron, Schedule, Timestamp};

let from: Timestamp = "2026-03-08T06:59:00Z".parse()?;
let mut schedule = Schedule::new(from);
schedule.zone = "America/New_York".parse()?;
let cron: Cron = "30 2 * * *".parse()?;
assert_eq!(schedule.next_cron(&cron), Some("2026-03-08T07:30:00Z".parse()?));
# Ok::<(), Box<dyn std::error::Error>>(())
```

Parse zone names on write. For existing records only, `with_stored_zone` evaluates unknown names in UTC. The crate reads its compiled time zone data without a system clock, network or filesystem lookup. Compare `DATABASE_VERSION` and the [offset samples](https://github.com/ever-co/primitives/tree/develop/spec/schedule) when deploying with other runtimes.

`jiff` supplies civil calendar arithmetic and handles gaps and repeated hours. `jiff-tzdb` embeds versioned IANA transition data. Update its exact dependency and the shared offset digest together.

The host owns rule validation, bounded execution, persistence, dispatch and display. For a rule without an explicit start, use the supplied local anchor. Default seconds to zero and default minutes to zero when only an hour was specified.
