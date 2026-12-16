# @ever-co/recurrence

Compute repeating civil dates without reading a clock or using the machine's time zone. Resolve the current business day in the host, then pass a YYYY-MM-DD string.

```ts
import { nextOccurrences, recurrencePeriodAt } from '@ever-co/recurrence';

const plan = { frequency: 'MONTHLY', startOn: '2024-01-31' } as const;
nextOccurrences(plan, '2024-01-31', 2); // ['2024-02-29', '2024-03-31']
recurrencePeriodAt(plan, 0); // January 31 through February 28, runs February 29
```

Set `dayOfMonth` to `-1` for month end or to a number from 1 through 31. Leave it out to reuse the starting day. Use `iterateOccurrences` for large inclusive ranges. Array requests are bounded to 10,000 entries. Handle `RecurrenceError.code` and validate persisted rules before execution.

The [shared calendar contract](../../spec/recurrence/README.md) defines date boundaries and period semantics. The host owns holiday handling, missed runs, permissions, durable claims, creation and settlement.
