# Mutation budgets

Reserve the maximum number of rows a step can change before issuing writes. One budget belongs to one operation.

```ts
import { MutationBudget } from '@ever-co/mutation-budget';

const budget = new MutationBudget(1_000);
const first = budget.allocate(600);
const shares = budget.split(3);
// first covers [0, 600). The three shares cover 133 rows each. One row remains.
```

Check a whole plan with `fits` before starting. To reserve rows, call `allocate` or `split`. Both reject a request before changing any counters if it fails. Inspect the error code and details to decide whether to reschedule the step.

The caller enforces the reserved count and transaction boundary in its storage adapter. See the [contract](../../spec/mutation-budget/README.md) for limits and examples.
