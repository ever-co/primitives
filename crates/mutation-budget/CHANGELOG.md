# Changelog

## 0.1.0

Initial release. Account for the row mutations one call may make. A budget is opened only with an explicit total of 1 to
9007199254740991 rows — a total of zero is refused, never read as unlimited — one grant is 1 to 1000000 rows, a split is
into 1 to 16 parts with the remainder left free, and a grant that does not fit is refused whole as
`MUTATION_BUDGET_EXHAUSTED` with the requested, remaining, total and allocated row counts, granting nothing, so a plan
is measured before any row is written. `fits`, `shortfall_for` and `snapshot` answer for that plan and for the log line.
