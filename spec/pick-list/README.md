# Pick list transitions

Decide the next state of one pick list from a scoped snapshot. The list and line labels are the same as in [pick waves](../pick-wave/README.md). The actions and guards below apply to one list.

## Requests and results

Supply a current `status` and an `action`. For `assign`, include a boolean `hasPicker` indicating that the caller supplied a picker. For `complete` or `cancel`, include an ordered `lines` array of line states when available. Keep every line, including duplicate states and canceled rows.

- `{ next }` allows a move. Completion also includes `counts` for the supplied snapshot.
- `{ reason }` denies a move. Line refusals include a positive `count` of blocking rows.
- `{ need: "lines" }` asks for the line states. Supply them from the same snapshot and call again. An empty array records a known empty list.

State labels are case sensitive. Validate all supplied fields relevant to the action before applying the rules. Omit an unread array. Explicit null or undefined is invalid. TypeScript throws `PICK_LIST_INVALID_INPUT` on malformed input. Rust uses typed requests and rejects malformed fields on decoding. Ignore unrelated fields.

## Decision order

1. A list is open in PENDING, ASSIGNED or IN_PROGRESS. PICKED and CANCELED are closed. Refuse an action from a disallowed state with `PICK_LIST_ILLEGAL_TRANSITION` before requesting lines.
2. Only a PENDING list can be assigned. Without a picker return `PICK_LIST_NO_PICKER`. Otherwise move to ASSIGNED.
3. Starting a PENDING or ASSIGNED list moves it to IN_PROGRESS.
4. To complete an open list, request missing lines. Refuse any PENDING lines with `PICK_LINE_PENDING` and their count. Otherwise return PICKED and the line counts.
5. To cancel an open list, request missing lines. Refuse **every line other than PENDING** with `PICK_LIST_HAS_PICKS` and their count. This includes CANCELED lines even though a parent wave can retry its cancellation after withdrawals. Otherwise return CANCELED.

An open list without lines can complete or be canceled. These decisions do not start a parent, grant access, withdraw lines, change stock, write counters or emit events. The caller owns those effects and the revision check.

## Line counts

`lineCount` includes every row. Each PENDING row contributes to `pendingCount`. PICKED and SHORT contribute to `pickedCount`. SHORT and SKIPPED contribute to `shortCount`. SHORT contributes to both because recording a partial pick also records a shortage. CANCELED contributes only to the total. Count fresh lines again when updating counters after a write.
