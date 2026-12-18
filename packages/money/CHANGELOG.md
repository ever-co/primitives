# Changelog

## 0.1.2

`roundToIncrement` counts whole steps from the exact remainder of the amount and the increment, and quantises at the widest of the currency, the increment and the amount's own places instead of rounding the amount to the currency scale first. Two families change, and callers that quantise cash, credit or stock to a step must re-check both. An amount finer than its own currency is now quantised from what it is: `1.4999` against a one-unit step stays at `1` with the whole correction `-0.4999`, where it answered `2` with a correction of `+0.50`, and `508.625` against `0.05` reports `0.025` rather than `0.02`, so `Money.add(amount, difference)` reproduces the quantised amount exactly. A step wider than the twelve working places no longer truncates the count to zero: `0.01` against `1000000000000` is one increment with UP, `0` with DOWN, HALF_UP and HALF_EVEN, and `ROUNDING_REQUIRED` with NONE; `500000000000.01` against the same step is one increment with HALF_EVEN. Two refusals are named now instead of surfacing as a parser error on the package's own answer: an increment or an amount carrying more than twelve places raises `MONEY_INVALID_SCALE`, and a quantisation that would need more than fourteen integer places raises `MONEY_ROUNDING_OVERFLOW`. The quantised amount is returned at the wider of the currency and the increment, so a one-unit step on a two-place currency no longer yields an amount with three decimal places or minor units scaled by the step; the correction keeps the full quantising scale, where it is exact. `MONEY_ROUNDING_INCREMENT_ZERO` covers every zero spelling. No signature changes. Rust carries the same contract as `Money::round_to_increment` and the identical shared vectors.

`MONEY_AMOUNT_OVERFLOW` is a new refusal: an operation whose result needs more integer places than a
monetary amount may hold now says so, naming the operation. Before, such a result reached the amount
parser and came back as `MONEY_NOT_DECIMAL_STRING`, an error that blames a caller whose input was
valid, and the Rust twin returned the broken value without any refusal at all. The rounding strategy
also refuses an input outside the fourteen integer places, with `MONEY_NOT_DECIMAL_STRING`, the code
the money boundary already uses for the same input, so a tenant-registered strategy and `Money` answer
the same way. Signatures are unchanged; a caller that quantised or added near the ceiling and used to
receive `MONEY_NOT_DECIMAL_STRING` now receives `MONEY_AMOUNT_OVERFLOW`.

## 0.1.1

Preserve the remainder at apparent ties and exact division boundaries. Callers using UP, HALF_EVEN or NONE should review prior rounding of quotients with nonzero digits beyond the four guard places. No signature changes.

## 0.1.0

Initial release. Exact decimal arithmetic, currency precision, rounding and allocation.
