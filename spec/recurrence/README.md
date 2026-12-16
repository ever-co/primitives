# Calendar recurrence

Use Gregorian days from 0001-01-01 through 9999-12-31. A day has no time or offset. The caller chooses the business day using its own time zone. Every interval is a positive safe integer. A missing interval is one.

- Daily and weekly rules add one or seven days per interval from the original start. Ignore a valid day-of-month setting on these rules.
- Monthly, quarterly, half-yearly and yearly steps are one, three, six and twelve months. Use the original day, an explicit day from 1 through 31 or the last day with -1. Clamp to the shorter month's last day. If the first anchor precedes the start, advance one full interval. A shorter month never moves the next anchor.
- Indices are zero-based. Return no occurrence for a negative index, an exhausted count, a date after the inclusive end or a day beyond the supported calendar. Zero count and an end before the start both yield an empty sequence.
- Rank is the last unbounded index on or before the requested day. It ignores count and end, and is -1 before the first occurrence. Preview is strictly after a day. Ranges include both ends. Materialized arrays allow at most 10,000 entries. Use an iterator for longer ranges.
- A period starts at its unbounded occurrence. It ends the day before the next unbounded occurrence, which is the run day. Reject an unrepresentable boundary. Validate days, counts and indices before arithmetic.

## Fixtures

For each rule in [examples](vectors/examples.json), compare dates at indices 0 through 9 and periods at 0, 1 and 7. Rank boundaries are offsets of -3, 0, 1, 28, 40, 365 and 800 days from the start. Preview six after day 800. The inclusive span covers offsets 354 through 380.
