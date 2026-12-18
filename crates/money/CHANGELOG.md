# Changelog

## 0.1.2

`Money::round_to_increment` matches the TypeScript twin: the step count comes from the exact remainder, the quantising scale is the widest of the currency, the increment and the amount's own places, the quantised value is returned at the wider of the currency and the increment while the correction keeps the full scale, an increment of zero is refused with `MONEY_ROUNDING_INCREMENT_ZERO`, an inexact amount is refused in `RoundingMode::None`, an increment or amount with more places than the working twelve is refused with `MONEY_INVALID_SCALE`, and a quantisation needing more integer places than an amount may hold is refused with `MONEY_ROUNDING_OVERFLOW`. The shared money vectors now carry the increment cases.

`MONEY_AMOUNT_OVERFLOW` (`MoneyError::AmountOverflow`) is a new refusal, and it closes a real defect:
`Money::add`, `subtract`, `multiply`, `divide`, `round` and `allocate` built the result without
checking it against the amount contract, so a fourteen-place amount plus one, or a rounding carry,
produced a `Money` holding fifteen integer places, which then failed in its own `minor_units` or
storage conversion, or was written to a `numeric(20,6)` column. Every value now returns through one
checked construction. `allocate` refuses when the whole it is about to split no longer fits. Input
outside the contract keeps `MONEY_NOT_DECIMAL_STRING`.

The refusal order is now the same as the TypeScript twin's. `Money::multiply` and `Money::divide`
measure the product and the quotient against the amount contract before the rounding mode is read, so a
value that cannot be an amount answers `MONEY_AMOUNT_OVERFLOW` under `RoundingMode::None` too: the twins
used to answer the same `multiply` with `MONEY_AMOUNT_OVERFLOW` and `ROUNDING_REQUIRED`.
`Money::round_to_increment` refuses an increment with more integer places than a monetary amount may hold
with `MONEY_NOT_DECIMAL_STRING`, the code the TypeScript strategy already used for that increment.
`Decimal::rounded` refuses a result that needs more than fourteen integer places with
`MONEY_AMOUNT_OVERFLOW`: `Money::round` already refused such a carry, but the rounding seam on its own
answered `100000000000000` for `99999999999999.5` at zero places. The seam still accepts a wide working
value — a 24-place product still rounds to `1.000000000002` — because the contract belongs to the answer,
not to the intermediate an operation produced.

## 0.1.1

Exact scaled integers, monetary arithmetic, rounding and allocation. Shared decimal and money fixtures.
