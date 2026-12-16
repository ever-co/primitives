# Exact quantities and stock changes

All unit counts are integers from 0 through 9,007,199,254,740,991 inclusive. Use the same unit and scale for a single stock row. Signed zero denotes zero in numeric fields. Decimal text is unsigned.

## Conversion

1. Check the scale first. It must be an integer from 0 through 12 or the result is `INVALID_SCALE`.
2. Require one or more ASCII digits with no leading zero unless the whole part is zero. An optional decimal point must be followed by one through *scale* digits. Reject signs, surrounding whitespace, grouping, exponents, partial values and extra fractional digits, even zeroes.
3. Pad the fractional part on the right to the chosen scale and combine the digits. Return the resulting unit count. Reject invalid syntax or an out-of-range count with `INVALID_QUANTITY`. Never round.
4. Reverse conversion accepts a unit count in range or returns `INVALID_QUANTITY`. Emit exactly *scale* fractional digits. At scale zero omit the decimal point.

For example, the maximum value at scale six is `9007199254.740991`. A database decimal column may have a wider range. Check text from the driver before converting to a number.

## Stock

Validate the starting tuple `[onHand, held, protected]` before all actions, including an empty plan. Each count must be in range. Reject with `INVALID_BALANCE` if held plus protected exceeds on hand. Availability equals on hand minus held minus protected.

Each action is a pair of kind and positive unit count. Check kind first (`INVALID_ACTION`), then quantity (`INVALID_QUANTITY`), then capacity. Preserve protected units throughout.

| Kind | Capacity | Effect | If short |
|---|---|---|---|
| hold | available | add to held | UNAVAILABLE |
| release | held | subtract from held | HOLD_MISSING |
| consume | held | subtract from held and on hand | HOLD_MISSING |

Apply actions in order. Return the final balance, or the first failure without exposing a partial result. An empty plan returns a copy. The calculations assume eligible holds for a single scoped balance. The caller owns authorization, per-hold limits, concurrency, persistence, replay and expiration.

The [examples](vectors/examples.json) use decimal triples of input, scale and result. Stock and plan examples give the starting tuple, one action or an ordered list, and the final tuple or error code.
