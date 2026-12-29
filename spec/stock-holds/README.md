# New stock holds

Evaluate a **new hold** against one location and item. Each call uses a single snapshot. The [examples](vectors/holds.json) are shared by both implementations.

## Inputs

- The requested quantity is positive. Quantities are decimal strings with one to fourteen whole digits and optionally a decimal point followed by one to six digits. Only ASCII digits are accepted. No leading zero except the single digit zero. Only on-hand stock can be negative, with a minus sign and nonzero magnitude. Reject exponents, whitespace, rounding and partial values.
- The level is null if the item is absent. Otherwise supply on-hand stock, existing reserved quantity, safety stock, the unlimited flag, the level's permission for backorders and the backorder limit. Null explicitly means no limit. Zero permits no excess. A missing limit is invalid. All quantities use the same unit.
- The host selects the stage. Use `preview` for the early read and `locked` for the current row inside the transaction. Only a host policy allowing negative stock can select `lockedAllowNegative`.
- Pass `requireStock` as true when the requester rules out backorders. False leaves the decision to the level. An affirmative request for a backorder can never grant permission on its own.

Invalid quantities return the error code `STOCK_HOLD_INVALID_INPUT`. Validate the request and all supplied level fields before evaluating policy, even for unlimited levels. Invalid wire types or unknown stages must be refused at the boundary. Compare integer millionths with enough range to retain every intermediate.

## Decision order

1. A missing level returns `INSUFFICIENT_AVAILABLE`. An unlimited level returns `PERMITTED`.
2. Compute total demand as reserved plus requested. Sellable stock equals on-hand stock minus safety stock.
3. When backorders are disabled by the level or the requester, return `INSUFFICIENT_AVAILABLE` if demand exceeds sellable stock. Equality passes. This check comes before the negative stock rule.
4. For a backorder in the ordinary locked stage, negative on-hand stock returns `NEGATIVE_ON_HAND` even with no limit.
5. For a capped backorder, the preview compares demand against sellable stock plus the limit. The locked stages compare against on-hand stock plus the limit, using zero as the lowest on-hand basis where negatives are permitted. Return `BACKORDER_LIMIT_EXCEEDED` only for a strict excess.
6. Otherwise return `PERMITTED`.

For example, ten on hand, six reserved, one protected and a limit of two allow five more in preview. A request for six fails that preview. The locked rule alone would allow six against the same snapshot. A failed preview ends the attempt. A passing preview must be checked again against the actual locked row. The stage inputs in the examples are independent observations.

This decision never reserves inventory. The host checks scope, identifies the level, reads the current policies, checks storage capacity, and commits the reservation and ledger entry together. Existing releases, transfers, consumption and corrections have their own rules. A decision about a new hold cannot replace their validation.
