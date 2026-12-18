# Changelog

## 0.1.2

`Money::round_to_increment` matches the TypeScript twin: the step count comes from the exact remainder, the quantising scale is the widest of the currency, the increment and the amount's own places, the quantised value is returned at the wider of the currency and the increment while the correction keeps the full scale, an increment of zero is refused with `MONEY_ROUNDING_INCREMENT_ZERO`, an inexact amount is refused in `RoundingMode::None`, an increment or amount with more places than the working twelve is refused with `MONEY_INVALID_SCALE`, and a quantisation needing more integer places than an amount may hold is refused with `MONEY_ROUNDING_OVERFLOW`. The shared money vectors now carry the increment cases.

## 0.1.1

Exact scaled integers, monetary arithmetic, rounding and allocation. Shared decimal and money fixtures.
