# Mutation budgets

An operation reserves rows before it writes. The budget tracks reservations in memory. A storage adapter is responsible for limiting the actual writes, rolling back a failed transaction and coordinating different processes.

## Accounting

The initial total is an integer from 1 through 9007199254740991. Each successful reservation covers a half-open range from the previous allocated count up to the new count. The first index is zero. A refused operation leaves both counters unchanged. Calls to `snapshot` return the allocated and remaining counts in that order.

A grant must contain 1 through 1000000 rows. A split requests 1 through 16 equal grants. Divide the remaining count by the number of parts, round down and leave the remainder available. If there are fewer rows than parts, report the number of parts as the minimum required count. If a share exceeds the single grant limit, refuse the entire split.

## Checking a plan

`fits` accepts an empty plan or a sequence of valid grants whose combined cost fits. Check each grant even if the total would fit. `shortfallFor` in TypeScript and `shortfall_for` in Rust measure only the positive rows in excess of the remaining budget. A negative step cannot cancel a reservation. An invalid plan can have zero shortfall. Neither check consumes any rows.

TypeScript accepts safe integer inputs and returns a bigint shortfall. It rejects noninteger or unsafe counts in the shortfall calculation. Rust accepts i128 counts and saturates the sum at i128::MAX. Counts within the shared safe integer input range have the same results in both runtimes.

## Refusals

| Code | Cause |
| --- | --- |
| `MUTATION_BUDGET_TOTAL_INVALID` | Missing or invalid initial allowance |
| `MUTATION_BUDGET_GRANT_INVALID` | Invalid step or oversized share |
| `MUTATION_BUDGET_PARTS_INVALID` | Invalid number of parts |
| `MUTATION_BUDGET_EXHAUSTED` | Valid grant or minimum split exceeds the available rows |

Validate the grant or part count before checking capacity. Exhaustion details contain requested, remaining, total, allocated and shortfall. The shortfall is requested minus remaining and is always positive. In a refused split, `requested` is the part count the budget could not each give a row to, never one synthetic row, so the shortfall is the rows one more caller would need.

## Shared examples

Each row in [the accounting cases](vectors/accounting.json) starts a separate budget. Each step holds the operation, input, expected outcome and resulting allocated count. A range is a triple of start, grant and end. Plan results contain a boolean and a decimal string for the exact shortfall. A string refusal omits the common `MUTATION_BUDGET_` prefix. The [exhaustion cases](vectors/exhaustion.json) publish the counts themselves: each row names the refusal code and the detail object it expects, and a shape refusal expects an empty one.
