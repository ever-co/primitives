# ever-mutation-budget

Account for the row mutations one call may make, and refuse a step that does not fit before it runs.

```rust
use ever_mutation_budget::MutationBudget;

let mut budget = MutationBudget::new(1_000)?;
let first = budget.allocate(600)?;
assert_eq!((first.start(), first.grant(), first.end()), (0, 600, 600));
assert!(budget.allocate(5_000).is_err(), "a step larger than the free budget is refused whole");
assert_eq!(budget.remaining(), 400, "a refusal grants nothing");
let shares = budget.split(3)?;
assert_eq!(shares.iter().map(|share| share.grant()).collect::<Vec<i128>>(), vec![133, 133, 133]);
assert_eq!(budget.remaining(), 1, "the remainder stays free in the budget");
# Ok::<(), Box<dyn std::error::Error>>(())
```

Check a plan with `fits` before starting. Handle a failed reservation through `BudgetFailure` or convert it into the shared domain error. The caller must enforce each reserved limit in the storage transaction.

Read the [shared contract](../../spec/mutation-budget/README.md) for all limits and refusal codes.

Only the budget can issue reservations and exhaustion reports. Their fields cannot be forged by a caller.

```compile_fail
use ever_mutation_budget::Allocation;
let _ = Allocation { start: i128::MAX, grant: 1 };
```

```compile_fail
use ever_mutation_budget::Exhaustion;
let _ = Exhaustion { requested: i128::MAX, remaining: 0, total: 1, allocated: 1 };
```
