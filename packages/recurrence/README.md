# @ever-co/recurrence

Compute repeating civil dates without reading a clock or using the machine's time zone. Resolve the current business day in the host, then pass a YYYY-MM-DD string.

```ts
import { nextOccurrences, recurrencePeriodAt } from '@ever-co/recurrence';

const plan = { frequency: 'MONTHLY', startOn: '2024-01-31' } as const;
nextOccurrences(plan, '2024-01-31', 2); // ['2024-02-29', '2024-03-31']
recurrencePeriodAt(plan, 0); // January 31 through February 28, runs February 29
```

Set `dayOfMonth` to `-1` for month end or to a number from 1 through 31. Leave it out to reuse the starting day. Use `iterateOccurrences` for large inclusive ranges. Array requests are bounded to 10,000 entries. Handle `RecurrenceError.code` and validate persisted rules before execution.

## Choose weekdays and exclude dates

```ts
const reminders = {
  frequency: 'WEEKLY', startOn: '2025-01-01', weekdays: ['MONDAY', 'WEDNESDAY'],
  interval: 2, startWeekOn: 'MONDAY', skipDates: ['2025-01-13'], maxOccurrences: 4,
} as const;
nextOccurrences(reminders, '2024-12-31', 4); // ['2025-01-01', '2025-01-15', '2025-01-27']
```

A listed exclusion keeps its position for counts and accounting. For a monthly rule, set `skipMissingDay: true` to omit short months. Use `weekdayOfMonth: { weekday: 'FRIDAY', position: -1 }` for the last Friday or positions 1 through 5 to count from the beginning. A missing fifth weekday consumes no position.

## Upgrading from 0.1

Rules without the new fields keep their behavior. The new fields now affect validation and output. Check stored objects for fields previously used as unrelated metadata. Upgrade all readers before saving extended schedules. Older readers ignore these fields and can calculate different dates.

The [shared calendar contract](../../spec/recurrence/README.md) defines date boundaries and period semantics. The host owns holiday handling, missed runs, permissions, durable claims, creation and settlement.
