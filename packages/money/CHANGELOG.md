# Changelog

## 0.1.2

`roundToIncrement` now counts whole steps from the exact remainder of the amount and the increment. Before this a step wider than the twelve guard places truncated the count to zero, so `0.01` against an increment of `1000000000000` answered zero under UP, HALF_UP and HALF_EVEN and answered zero instead of `ROUNDING_REQUIRED` under NONE; `500000000000.01` against the same increment answered zero under HALF_EVEN. Callers that quantise cash, credit or stock to a step must re-check results whose increment carries more than twelve places. `MONEY_ROUNDING_INCREMENT_ZERO` is also raised for an increment written as `0` with any sign. No signature changes. Rust gains the same contract as `Money::round_to_increment`, so the crate carries the identical shared vectors.

## 0.1.1

Preserve the remainder at apparent ties and exact division boundaries. Callers using UP, HALF_EVEN or NONE should review prior rounding of quotients with nonzero digits beyond the four guard places. No signature changes.

## 0.1.0

Initial release. Exact decimal arithmetic, currency precision, rounding and allocation.
