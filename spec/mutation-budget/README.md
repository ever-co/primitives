# Declared mutation budgets

A migration, a backfill or a dispatcher loop says how many row mutations it may make, and consumes them as it goes. The budget exists so a run that would mutate more than it was allowed to refuse before it wrote anything.

## Declaration

1. There is no ambient budget. A budget is opened with an explicit total of 1 to 9007199254740991; anything else is `MUTATION_BUDGET_TOTAL_INVALID`. A total of zero is refused rather than read as unlimited.
2. One grant is 1 to 1000000 rows, else `MUTATION_BUDGET_GRANT_INVALID`. The cap is what keeps a single step from spending a whole migration's allowance in one call.
3. A split is into 1 to 16 parts, else `MUTATION_BUDGET_PARTS_INVALID`. Each part receives `remaining / parts` rows and the remainder stays free, so the parts never add up to more than what was available.
4. A migration that declares no budget is refused by `ever-migration-ownership` as `MIGRATION_LEDGER_BUDGET_MISSING`. There is no global default to inherit: a default small enough to be useful blocks a legitimate backfill mid-release, and a default large enough to avoid that never refuses anything.

## Consumption

Grant in order. A grant that does not fit reports `MUTATION_BUDGET_EXHAUSTED` with the requested, remaining, total and allocated row counts and grants nothing, so a caller keeps its full budget and can split the work instead of applying half of it. `fits` and `shortfall_for` measure a whole plan before any of it runs; `snapshot` reports rows consumed and rows still free for the log line.

Exhaustion is not a failure of the guard: it is the guard reporting, in row counts, the point at which the caller must stop, chunk or reschedule.

## TypeScript twin

No TypeScript twin here, deliberately. The TypeScript side that spends a budget while running migrations is
`@ever-co/nestjs-migrations` in `ever-co/modules`, and `ever-migration-ownership` accounts for those budgets on the Rust
side, so a second published budget in this repository would be a second authority for one contract. No published vectors
either, because there is no second implementation to replay them against yet.

Decision 2026-12-19: the authority for the TypeScript half is `ever-co/modules/@ever-co/nestjs-migrations`, cited at
`packages/nestjs-migrations/src/index.ts:43` — `MigrationHost`, the runner that spends a budget while it applies
migrations. The budget total itself has no TypeScript statement to replay yet, so no vectors are published for it.

Codes: `MUTATION_BUDGET_TOTAL_INVALID`, `MUTATION_BUDGET_GRANT_INVALID`, `MUTATION_BUDGET_PARTS_INVALID`, `MUTATION_BUDGET_EXHAUSTED`.
