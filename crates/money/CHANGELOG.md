# Changelog

## 0.1.2

`Money::round_to_increment` matches the TypeScript twin: the step count comes from the exact remainder, an increment of zero is refused with `MONEY_ROUNDING_INCREMENT_ZERO`, and an inexact amount is refused in `RoundingMode::None`. The shared money vectors now carry the increment cases.

## 0.1.1

Exact scaled integers, monetary arithmetic, rounding and allocation. Shared decimal and money fixtures.
