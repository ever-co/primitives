# Changelog

## 0.1.1

`StockChange::new` refuses a unit count outside 1 through 9,007,199,254,740,991 with `INVALID_QUANTITY` at the point where the pair is decoded, instead of returning an action whose application would reject it. Shared fixtures gained `reverse` and `actions` rows.

## 0.1.0

Initial release with checked decimal conversions and ordered stock changes.
