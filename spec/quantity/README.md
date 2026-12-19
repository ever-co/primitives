# Exact quantities and stock changes

All unit counts are integers from 0 through 9,007,199,254,740,991 inclusive. Use the same unit and scale for a single stock row. Signed zero denotes zero in numeric fields. Decimal text is unsigned.

Every value a function hands back is checked against that contract first. No function returns a unit count, a balance or a text that breaks it: a count outside 0 through 9,007,199,254,740,991 is refused, and a conversion never reports more fractional digits or a wider count than the scale and the input it was given. Refusal is the answer for an out-of-range value, never a rounded, truncated or padded one.

## Conversion

1. Check the scale first. It must be an integer from 0 through 12 or the result is `INVALID_SCALE`.
2. Require one or more ASCII digits with no leading zero unless the whole part is zero. An optional decimal point must be followed by one through *scale* digits. Reject signs, surrounding whitespace, grouping, exponents, partial values and extra fractional digits, even zeroes.
3. Pad the fractional part on the right to the chosen scale and combine the digits. Return the resulting unit count. Reject invalid syntax or an out-of-range count with `INVALID_QUANTITY`. Never round.
4. Reverse conversion accepts a unit count in range or returns `INVALID_QUANTITY`. Emit exactly *scale* fractional digits. At scale zero omit the decimal point.

For example, the maximum value at scale six is `9007199254.740991`. A database decimal column may have a wider range. Check text from the driver before converting to a number.

## Stock

Validate the starting tuple `[onHand, held, protected]` before all actions, including an empty plan. An operation takes an action as the pair `[kind, units]` and runs the starting tuple as its first stage and the action pair as its second, so an input that breaks both contracts is answered with `INVALID_BALANCE`, the defect of the first stage, and in a plan a pair is checked only when the plan reaches it, so the first failure in order wins even when a later pair is malformed. Each count must be in range. Reject with `INVALID_BALANCE` if held plus protected exceeds on hand. Availability equals on hand minus held minus protected.

Each action is a pair of kind and positive unit count, where the count is an integer from 1 through 9,007,199,254,740,991. Check kind first (`INVALID_ACTION`), then quantity (`INVALID_QUANTITY`), then capacity. A runtime that decodes a pair before applying it refuses the pair where it decodes it: an unknown kind is `INVALID_ACTION`, a count outside 1 through 9,007,199,254,740,991 is `INVALID_QUANTITY`. It must not hand back an action carrying an out-of-range count. Preserve protected units throughout.

| Kind | Capacity | Effect | If short |
|---|---|---|---|
| hold | available | add to held | UNAVAILABLE |
| release | held | subtract from held | HOLD_MISSING |
| consume | held | subtract from held and on hand | HOLD_MISSING |

Apply actions in order. Return the final balance, or the first failure without exposing a partial result. An empty plan returns a copy. The calculations assume eligible holds for a single scoped balance. The caller owns authorization, per-hold limits, concurrency, persistence, replay and expiration.

The [examples](vectors/examples.json) use decimal triples of input, scale and result. `reverse` examples give a unit count, a scale and the text or error code. `actions` examples give a kind, a unit count and the code the action boundary must answer, or `ACCEPT` when the pair is a valid action; the pair is checked there, before any capacity. Stock and plan examples give the starting tuple, one action or an ordered list, and the final tuple or error code. `V10`-`V17` and `B17`-`B23` break both contracts at once and carry the code of the first stage. Both runtimes run every example.

