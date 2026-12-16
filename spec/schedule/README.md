# Scheduling contract

The caller supplies an anchor and optionally the current time. Search strictly after the later instant. Skip missed slots. The end instant is inclusive and an exhausted run count stops the series. No occurrence, invalid inputs and exhausted searches return no next instant.

## Cron

Read minute, hour, day of month, month and day of week in that order. Each field supports decimal values, lists, ascending ranges, a wildcard and positive integer steps. A single value with a step continues to the end of its field. Month and weekday names accept English three-letter abbreviations. Sunday is 0 or 7. A restricted day of month and a restricted weekday match if either matches. Ignore seconds when testing a minute. Look ahead at most 44,640 whole minutes from the next minute, including that first minute.

The parser accepts up to 4,096 UTF-16 code units and rejects unsafe integer steps. The template validator limits input to 120. Invalid expressions raise `SCHEDULE_CRON_INVALID` when parsed directly.

## Time zones and recurrence

Validate new zone names against the runtime's time zone database. Accept UTC and GMT. Reject bare abbreviations and offset strings. For older records a missing or unknown name uses UTC. Choose the earlier instant of a repeated local time. For a gap, apply the prior offset so the slot moves forward by the length of the gap. A floating date carries local calendar fields in its UTC fields. Never persist it as the execution instant.

A rule takes precedence over cron. The host parses rules of up to 200 characters. Preserve an explicit start or anchor the series on the original local slot at minute precision. Default absent seconds to zero, and minutes to zero when only an hour is specified. If the time of day must survive a moved slot, provide it explicitly. Enforce host resource limits on each rule evaluation. Date arithmetic cannot interrupt a blocking rule engine.

[Shared vectors](vectors/schedules.json) cover calendar boundaries, parser errors, zone names, repeated hours, half-hour changes and skipped days.
