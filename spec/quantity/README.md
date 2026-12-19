# Exact quantities and stock changes

All unit counts are integers from 0 through 9,007,199,254,740,991 inclusive. Use the same unit and scale for a single stock row. Signed zero denotes zero in numeric fields. Decimal text is unsigned.

Every value a function hands back is checked against that contract first. No function returns a unit count, a balance or a text that breaks it: a count outside 0 through 9,007,199,254,740,991 is refused, and a conversion never reports more fractional digits or a wider count than the scale and the input it was given. Refusal is the answer for an out-of-range value, never a rounded, truncated or padded one.

## Conversion

1. Check the scale first. It must be an integer from 0 through 12 or the result is `INVALID_SCALE`.
2. Require one or more ASCII digits with no leading zero unless the whole part is zero. An optional decimal point must be followed by one through *scale* digits. Reject signs, surrounding whitespace, grouping, exponents, partial values and extra fractional digits, even zeroes.
3. Pad the fractional part on the right to the chosen scale and combine the digits. Return the resulting unit count. Reject invalid syntax or an out-of-range count with `INVALID_QUANTITY`. Never round.
4. Reverse conversion accepts a unit count in range or returns `INVALID_QUANTITY`. Emit exactly *scale* fractional digits. At scale zero omit the decimal point.

For example, the maximum value at scale six is `9007199254.740991`. A database decimal column may have a wider range. Check text from the driver before converting to a number.

## Arithmetic

Arithmetic works on the unit count the conversion pair already returns: conversion hands one over and reverse conversion takes one back. It carries no scale of its own. The scale stays with the column or the row the count came from, and every operand of one expression is the caller's duty to measure at the same unit and the same scale.

Stock and conversion counts stay unsigned. Arithmetic spans -9,007,199,254,740,991 through 9,007,199,254,740,991 inclusive, because a reversal - a count taken from zero - a write-off and a difference between two levels are quantities the products already write, and the floor that belongs to a stock row is enforced by the stock operation, not by the arithmetic. A count outside that range is refused with `INVALID_QUANTITY`, whatever the operation.

`add` returns the sum of two counts. `subtract` takes each count of a list from the first one, in order, and an empty list is the identity. `sum` adds a list, and an empty list is zero, the same start a fold uses. `compare` returns -1, 0 or 1. `negate` returns the same amount in the opposite direction, so `subtract(0, [x])` and `negate(x)` answer the same thing.

`multiplyRatio(value, numerator, denominator)` scales a count by an exact ratio and answers only when the division is exact: a ratio that leaves a remainder is a result the precision given cannot state, so it is refused with `INVALID_QUANTITY` rather than rounded, and the rounding direction stays with the caller, which is the only one that knows the scale it wants. `divideUnits(total, parts)` splits a count into `parts` lots - the quotient to every lot and the remainder carried by the leading lots in list order - so the answer is exactly `parts` counts, their sum is `total`, and no two lots differ by more than one unit; `parts` above `total` is an answer with empty lots, not a refusal. `allocate(total, weights)` shares a count across one lot per weight, in proportion to the weights: every lot gets the floor of its exact share and the leftover units, always fewer than the number of lots, go to the lots with the largest remainders - ranked remainder first, then the larger weight, then the earlier lot, the ranking the money kit already publishes for its own allocation - so the answer sums to `total` and no lot differs from its exact share by a whole unit. A weight of zero is a lot that gets nothing and never borrows a unit. A remainder is owned by those lots and is never dropped, shared evenly or rounded away. A divisor of zero lots, an empty list, an all-zero list of weights, a negative weight or a weight total outside the range is `INVALID_QUANTITY`: the published codes name no refusal of their own for a divisor an operation cannot use, and a seventh code is not invented here.

Nothing here rounds, truncates or narrows. A fold is measured against the range at every step, so a total that leaves it is refused there and a later operand that would have brought it back does not rescue it: `sum([MAX, 1, -1])` is `INVALID_QUANTITY` and `sum([MAX, -1, 1])` is `MAX`. Two in-range counts can add outside the range - `|a| <= 2^53 - 1` and `|b| <= 2^53 - 1` give `|a + b| <= 2^54 - 2 = 18014398509481982` - so the ceiling is the contract's, not the runtime's. In a 64-bit signed integer the intermediate itself always fits, `2^54 - 2 < 2^63 - 1`. In a runtime that publishes a count as a double the fold is computed in `BigInt`, because `2 * (2^53 - 1) > 2^53 - 1` and an odd sum above `2^53 - 1` is not exactly representable as a double; the published answer is still a number because every value outside the range is refused before it is handed back. A ratio is the same rule measured at a wider step: `|value * numerator|` reaches `(2^53 - 1)^2 = 81129638414606663680000205281`, which fits `i128` - its largest value is `170141183460469231731687303715884105727` - and needs `BigInt` where a count is a double, and the quotient is refused unless it is inside the range. A number of lots is a count too, so it is bounded by `9,007,199,254,740,991` as well.

An arithmetic result is a quantity, not yet a stock movement. An action pair still requires a count of 1 through 9,007,199,254,740,991, so a negative or an oversized result re-enters the stock boundary as `INVALID_QUANTITY`.

## Stock

Validate the starting tuple `[onHand, held, protected]` before all actions, including an empty plan. An operation takes an action as the pair `[kind, units]` and runs the starting tuple as its first stage and the action pair as its second, so an input that breaks both contracts is answered with `INVALID_BALANCE`, the defect of the first stage, and in a plan a pair is checked only when the plan reaches it, so the first failure in order wins even when a later pair is malformed. Each count must be in range. Reject with `INVALID_BALANCE` if held plus protected exceeds on hand. Availability equals on hand minus held minus protected.

Each action is a pair of kind and positive unit count, where the count is an integer from 1 through 9,007,199,254,740,991. Check kind first (`INVALID_ACTION`), then quantity (`INVALID_QUANTITY`), then capacity. A runtime that decodes a pair before applying it refuses the pair where it decodes it: an unknown kind is `INVALID_ACTION`, a count outside 1 through 9,007,199,254,740,991 is `INVALID_QUANTITY`. It must not hand back an action carrying an out-of-range count. Preserve protected units throughout.

| Kind | Capacity | Effect | If short |
|---|---|---|---|
| hold | available | add to held | UNAVAILABLE |
| release | held | subtract from held | HOLD_MISSING |
| consume | held | subtract from held and on hand | HOLD_MISSING |

Apply actions in order. Return the final balance, or the first failure without exposing a partial result. An empty plan returns a copy. The calculations assume eligible holds for a single scoped balance. The caller owns authorization, per-hold limits, concurrency, persistence, replay and expiration.

The [examples](vectors/examples.json) use decimal triples of input, scale and result. `add` and `compare` examples give two unit counts, `subtract` a first count and a list, `sum` a list, `negate` one count, `multiplyRatio` a count with a numerator and a denominator, `divideUnits` a count and a number of lots, `allocate` a count and a list of weights, and the expected value is the count, the list of lots or the code the answer must be. `reverse` examples give a unit count, a scale and the text or error code. `actions` examples give a kind, a unit count and the code the action boundary must answer, or `ACCEPT` when the pair is a valid action; the pair is checked there, before any capacity. Stock and plan examples give the starting tuple, one action or an ordered list, and the final tuple or error code. `V10`-`V17` and `B17`-`B23` break both contracts at once and carry the code of the first stage. Both runtimes run every example. The arithmetic families are produced by `tools/quantity-vectors.mjs`, which writes them from the sentences above rather than from either runtime; the conversion and stock families are carried through unchanged by the same run.

