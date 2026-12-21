# Number series

Plan one operation on an already selected series. The caller passes a snapshot and a UTC instant. A plan alone reserves nothing.

## Input

All fields in the [examples](vectors/series.json) are required except that only `advance` reads `target`. Extra fields are ignored. Use a named record.

- `nextValue` is the next integer available, from 0 through 2147483647. `step` is a positive integer up to the same limit. These bounds describe a signed 32-bit storage column.
- `active` is a boolean. `prefix` is Unicode text, possibly empty. `padding` is a minimum digit count from 0 through 1024, an integer. The cap bounds the amount of generated padding.
- `policy` is NEVER, DAILY, MONTHLY or YEARLY. `at` is the instant to evaluate. `lastResetAt` is the recorded instant or explicit null.
- Instants are valid Gregorian UTC dates from year 0001 through 9999 in exactly `YYYY-MM-DDTHH:mm:ss.sssZ` form, with hours 00 through 23 and seconds 00 through 59.
- `action` is allocate, reset or advance. An advance requires a positive integer `target` at most 2147483647.

## Decision

1. Validate the entire input. Reject allocation from an inactive series. Administrative operations can also apply to an inactive series.
2. NEVER preserves the counter and stamp. For other policies find midnight UTC at the start of the day, month or year containing `at`. With no stamp, record this boundary and keep the configured counter (`started`). With a stamp strictly earlier than the boundary, restart at 1 and record `at` rounded down to the whole second (`restarted`). Otherwise keep both values, including any future stamp. Report `unchanged` when the stamp is preserved.
3. For allocate, issue the resulting value. Format its decimal digits with leading zeroes to the minimum width, then prepend the prefix. Never truncate digits. Add the step to obtain the stored counter. For reset, require a restart and leave the counter at 1. For advance, require a target above the resulting counter and store the target. An advance must leave room for the next allocation. Refuse an overflowing write before returning a plan.
4. Return the original `observed` counter and stamp, their `replacement`, the `period` decision and the `issued` value and formatted string. Both administrative operations return null for `issued`. Errors return no plan.

| Code | Reason |
| --- | --- |
| SERIES_INVALID_INPUT | Required field absent or outside its domain |
| SERIES_INACTIVE | Allocation disabled |
| SERIES_RESET_NOT_DUE | Manual restart would discard a current or unrecorded period, or policy is NEVER |
| SERIES_NOT_FORWARD | Target no higher than the effective counter |
| SERIES_EXHAUSTED | An allocation or the allocation after an advance would overflow |

## Committing a plan

The host checks scope, authorization, administrative guards and replay keys. Protect the entire snapshot with a lock or revision check and commit both replacement fields with the dependent write. Comparing the counter alone misses a restart from 2 that issues 1 with step 1 and stores 2 again. Discard a losing plan. Re-read before retrying an allocation and report a conflicting administrative operation. Only expose an issued value after commit. Include the series and period in the identity when numbers can repeat.
