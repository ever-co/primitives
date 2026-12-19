# ever-mutation-budget

Account for the row mutations one call may make, and refuse a step that does not fit before it runs.

```rust
use ever_mutation_budget::MutationBudget;

let mut budget = MutationBudget::new(1_000)?;
let first = budget.allocate(600)?;
assert_eq!((first.start, first.grant, first.end()), (0, 600, 600));
assert!(budget.allocate(5_000).is_err(), "a step larger than the free budget is refused whole");
assert_eq!(budget.remaining(), 400, "a refusal grants nothing");
let shares = budget.split(3)?;
assert_eq!(shares.iter().map(|share| share.grant).collect::<Vec<i128>>(), vec![133, 133, 133]);
assert_eq!(budget.remaining(), 1, "the remainder stays free in the budget");
# Ok::<(), Box<dyn std::error::Error>>(())
```

Read the [published contract](../../spec/mutation-budget/README.md) first. There is no ambient budget: `MutationBudget::new` is the only way to open one, a total of zero rows is refused, and `MAX_GRANT` caps a single step so a dispatcher cannot spend the whole run in one call. A refusal reports `Exhaustion` with the requested, remaining, total and allocated row counts and grants nothing, so a plan is measured before any row is written. `ever-migration-ownership` refuses a migration that declares no budget. Handle refusals by `BudgetError::code`, `BudgetFailure::code` and `Exhaustion::code`.
