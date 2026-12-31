# Pick wave transitions

A wave groups pick lists. A decision describes one requested change to the wave. It returns either `{ next }` with the target state or `{ reason }` with a refusal. A refusal about offending rows also includes their positive `count`.

## Inputs

Supply the wave's current `status`, an `action` and the facts in the table for that action. Read all facts from the same scoped snapshot. Arrays contain one entry per row, including canceled rows. Keep repeats. An empty array asserts that there are no rows. Never substitute one for missing information.

| Action | Allowed status | Additional facts | Next state |
| --- | --- | --- | --- |
| `release` | DRAFT | `binned` flags for all lines | RELEASED |
| `start` | RELEASED | none | IN_PROGRESS |
| `complete` | IN_PROGRESS | `lists` and `lines` | PICKED or PARTIALLY_PICKED |
| `closeShort` | any except CLOSED and CANCELED | none | PARTIALLY_PICKED |
| `close` | PICKED or PARTIALLY_PICKED | `lists` | CLOSED |
| `cancel` | DRAFT, RELEASED or IN_PROGRESS | `lines` | CANCELED |

Each `binned` entry is a boolean. List states are PENDING, ASSIGNED, IN_PROGRESS, PICKED and CANCELED. Line states are PENDING, PICKED, SHORT, SKIPPED and CANCELED. State strings are case sensitive. Validate the required fields before deciding. TypeScript throws `PICK_WAVE_INVALID_INPUT` for malformed inputs. Rust accepts typed requests and rejects invalid fields when decoding the vectors. Ignore unrelated fields.

## Decision order

1. Refuse an action from any other wave state with `WAVE_ILLEGAL_TRANSITION`.
2. On release, count all false flags. Refuse a nonzero count with `PICK_LINE_UNBINNED`. An empty draft can be released.
3. On completion, refuse an empty list set with `WAVE_NO_LIST`. On completion or closure, count lists other than PICKED and CANCELED. Refuse a nonzero count with `PICK_LIST_OPEN`. Closure permits an empty list set.
4. On completion, any SHORT or SKIPPED line yields PARTIALLY_PICKED. Otherwise return PICKED, even if the only lists were canceled and there were no lines. Short closure explicitly selects PARTIALLY_PICKED and can repeat from that state.
5. On cancellation, count PICKED, SHORT and SKIPPED lines. Refuse a nonzero count with `PICK_LIST_HAS_PICKS`. A CANCELED line is a withdrawal, so it leaves a retry possible.

The host owns access checks, reads, timestamps, conflict detection, list and line updates, counters and events. Recheck the observed revision before writing. A successful decision alone says nothing about whether effects were applied.
