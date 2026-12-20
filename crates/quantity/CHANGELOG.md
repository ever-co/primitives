# Changelog

## 0.1.1

`StockChange::new` refuses a unit count outside 1 through 9,007,199,254,740,991 with `INVALID_QUANTITY` at the point where the pair is decoded, instead of returning an action whose application would reject it. Shared fixtures gained `reverse` and `actions` rows.

`apply_stock_change` and `plan_stock_changes` retain their typed signatures. `apply_stock_action` and `plan_stock_actions` accept raw `[kind, units]` pairs and decode them in order after validating the starting balance. A malformed pair therefore cannot mask an invalid balance or an earlier stock failure. Shared fixtures cover these cases in `V10`–`V17` and `B17`–`B23`.

## 0.1.0

Initial release with checked decimal conversions and ordered stock changes.
