# Return receipt planning

A return can arrive over several deliveries. A unit that arrives damaged counts toward the request. Keep sound and damaged units separate in the line update. The caller supplies the complete current return in `lines` and only this delivery in `deliveries`. Each list must be nonempty.

Each row has an opaque nonempty string `id` and two nonnegative decimal strings. The `received` count covers sound units only. The `damaged` count covers damaged units only. The snapshot also states a positive `requested` quantity. Counts in the snapshot are cumulative. Delivery counts are increments.

Use one through fourteen ASCII integer digits without redundant leading zeroes. A decimal point may introduce one through six fractional digits. Signs, spaces, exponents, numbers and excess digits are invalid. Do no rounding. Use exact units of one millionth. Every output count has six fractional digits. Whole-return totals can exceed the range of an individual line.

1. Check both lists, then read the snapshot in order. Check identity and uniqueness before quantities. The existing sound and damaged counts combined cannot exceed the request.
2. Visit deliveries in order. Reject a repeated id, then check that the id names a snapshot line. Check both increments. Their sum must be positive and cannot exceed what remains on the line. A failure returns no plan.
3. Return `updates` in delivery order with cumulative sound and damaged counts, plus the outstanding amount of each changed line. For the entire snapshot including untouched lines, return `accounted` (all sound and damaged units) and `outstanding` (all requested units less all accounted units).

| Code | Reason |
| --- | --- |
| RETURN_INVALID_INPUT | Invalid shape, missing value, malformed quantity or zero request |
| RETURN_DUPLICATE_LINE | Repeated id in one list |
| RETURN_UNKNOWN_LINE | No matching snapshot line |
| RETURN_EMPTY_DELIVERY | Both increments on a delivery row are zero |
| RETURN_QUANTITY_EXCEEDED | Existing or resulting line counts exceed the request |

The [shared examples](vectors/receipts.json) cover split deliveries, damaged units, storage boundaries and refusals. The host validates that all lines belong to the same return. It owns retry handling, concurrent writes, stock movements and refunds.
