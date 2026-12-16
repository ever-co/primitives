# @ever-co/schedule

Calculate the next run of a five-field cron expression from an explicit date. The result is a UTC instant. A caller can use the same policy for previews and dispatch.

```ts
import { isIanaTimeZone, nextCronOccurrence } from '@ever-co/schedule';

const timezone = 'Europe/Madrid';
if (!isIanaTimeZone(timezone)) throw new RangeError('Unknown time zone');
const next = nextCronOccurrence({
  from: new Date('2026-03-28T12:00:00Z'),
  cron: '30 2 * * *',
  timezone,
});
// The missing 02:30 moves to 03:30 local time, or 01:30 UTC.
```

For recurrence rules, pass your application's rule constructor to `bindRecurrence`. The host must supply a bounded, trusted implementation with a parser, a strictly advancing cursor and a text formatter. The package does not start timers, store state or install a recurrence library.

Use the zone validator before saving a schedule. Previously stored unknown zones fall back to UTC at evaluation time. English descriptions are for display only. Preserve the expression when saving it.

[Scheduling contract and examples](https://github.com/ever-co/primitives/tree/develop/spec/schedule)
