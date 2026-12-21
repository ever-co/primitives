# Retry delays

Given a failed attempt and a schedule, calculate how many milliseconds to wait. The host chooses which failures to retry, owns the clock, supplies any random sample and claims the work. Both runtimes use [the same vectors](vectors/delays.json).

## Inputs in validation order

1. A plan sets `maxAttempts`, including the original attempt, and an ordered array of `delaysMs`. The budget must be positive. Every delay must be nonnegative. Only a budget of one permits an empty list. Validate even unused entries. Invalid plans raise `RETRY_INVALID_PLAN`.
2. The failed `attempt` starts at one. Reject a nonpositive count with `RETRY_INVALID_ATTEMPT`. Counts and delays must be safe integers (up to 9007199254740991). An invalid integer uses the error for its field.
3. Optional jitter supplies both a `fraction` and a `sample`, each finite in the closed interval [0, 1]. Otherwise raise `RETRY_INVALID_JITTER`. A host can omit jitter to get an exact delay. Validate before checking exhaustion.

## Result

At or above the attempt budget return `null` in TypeScript or `None` in Rust. Zero milliseconds is an immediate retry. Otherwise use the first delay for attempt one, the second for attempt two and so on. Repeat the final value when the count exceeds the list length.

When jitter is present, compute `base + (base * fraction) * (sample * 2 - 1)` in binary64, rounding only the final delay to the nearest millisecond with ties upward. The first step also receives jitter. A result above the safe integer limit raises `RETRY_DELAY_OVERFLOW`. Apply any absolute time limit or timestamp range check separately in the host.
