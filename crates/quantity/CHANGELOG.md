# Changelog

## 0.1.1

`StockChange::new` refuses a unit count outside 1 through 9,007,199,254,740,991 with `INVALID_QUANTITY` at the point where the pair is decoded, instead of returning an action whose application would reject it. Shared fixtures gained `reverse` and `actions` rows.

`apply_stock_change` and `plan_stock_changes` now take the action as the pair `[kind, units]` and check the starting tuple before they decode it, so an input that breaks both contracts answers `INVALID_BALANCE` here as it does in the TypeScript twin. In a plan a pair is decoded only when the plan reaches it, so the first failure in order is the answer even when a later pair is malformed. `StockChange::new` still refuses an out-of-contract pair, and `StockChange::apply` applies an already decoded action with the same stage order. Shared fixtures gained the doubly-invalid rows `V10`-`V17` and `B17`-`B23`.

## 0.1.0

Initial release with checked decimal conversions and ordered stock changes.
