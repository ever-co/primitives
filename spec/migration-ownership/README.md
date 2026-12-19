# Who owns which migration and which table

One installation has one schema history. A co-installed Gauzy, Teams and Demand release must agree, before anything runs, which product owns each migration and each table, and must refuse a migration that breaks that agreement instead of discovering it later in a database.

## Declaration

1. Each product of the coordinated release declares the complete list of tables it owns. An explicit list is the rule; a `warehouse` to `warehouse_*` naming convention passes the common table and misses the one that damages another product. A pattern match is only a warning, `pattern_warning`, printed beside a refusal.
2. Each migration states its order (0 to 9007199254740991, else `MIGRATION_LEDGER_ORDER_INVALID`), its product, the tables it touches, its kind, the 64 lowercase hex checksum of its bytes (else `MIGRATION_LEDGER_CHECKSUM_INVALID`) and its own mutation budget. No budget is `MIGRATION_LEDGER_BUDGET_MISSING`; a budget outside the published bound is `MIGRATION_LEDGER_BUDGET_INVALID`.
3. Names follow the rules `ever-migrations` already enforces: a table or concept name is 1 to 63 bytes of lowercase letters, digits or `_`, starting with a letter, else `MIGRATION_LEDGER_NAME_INVALID`. A migration must touch at least one table, or nothing can be checked.

## Refusals, in order

1. A product outside the coordinated release registering a migration is `MIGRATION_LEDGER_PRODUCT_NOT_ALLOWED`; a ledger naming no product is `MIGRATION_LEDGER_MISSING_PRODUCT`.
2. Two migrations claiming one order is `MIGRATION_LEDGER_DUPLICATE_ORDER`. Two products declaring one table is `MIGRATION_LEDGER_DUPLICATE_DECLARATION`, at construction.
3. A table under a mapped concept that belongs to another product is `MIGRATION_LEDGER_CONCEPT_CLAIM_CONFLICT`.
4. A table another product already owns is `MIGRATION_LEDGER_TABLE_CLAIM_CONFLICT`.
5. A table the registering product never declared is `MIGRATION_LEDGER_TABLE_UNLISTED`, even when its name looks exactly like that product's pattern.

The applied history is then checked against the ledger in ledger order: a history that is not a prefix is `MIGRATION_LEDGER_HISTORY_MISMATCH`, an applied record with different bytes is `MIGRATION_LEDGER_CHECKSUM_MISMATCH`, an applied record run by a product other than its owner is `MIGRATION_LEDGER_OWNER_MISMATCH`, and an applied record no product owns is `MIGRATION_LEDGER_UNOWNED_MIGRATION`. `missing` returns what the history still owes, in order, and a second run after a complete one returns nothing.

## Derived view

The ledger is built from the descriptors alone and is never a second list someone maintains: `report` prints the owner of every table and every migration for operator review, `owner_of_table`, `owner_of_migration`, `tables_of`, `declared_tables` and `plan_for` answer from the same descriptors. A table changes hands only by changing a declaration, which is a review event in Git.

## TypeScript twin

No TypeScript twin here, deliberately. The TypeScript half of a migration plan, its applied history and its identifiers
is `@ever-co/nestjs-migrations` in `ever-co/modules`, which reads the same release descriptors; a ledger published in
both repositories would be two authorities for one schema history, which is the thing this contract exists to prevent.
No published vectors either, because there is no second implementation to replay them against yet.

Decision 2026-12-19: the authority for the TypeScript half is `ever-co/modules/@ever-co/nestjs-migrations`, cited at
`packages/nestjs-migrations/src/index.ts:27` — `MigrationRecord`, the applied-history row this ledger mirrors.

Codes: `MIGRATION_LEDGER_NAME_INVALID`, `MIGRATION_LEDGER_ORDER_INVALID`, `MIGRATION_LEDGER_CHECKSUM_INVALID`, `MIGRATION_LEDGER_DUPLICATE_ORDER`, `MIGRATION_LEDGER_MISSING_PRODUCT`, `MIGRATION_LEDGER_PRODUCT_NOT_ALLOWED`, `MIGRATION_LEDGER_TABLE_CLAIM_CONFLICT`, `MIGRATION_LEDGER_CONCEPT_CLAIM_CONFLICT`, `MIGRATION_LEDGER_HISTORY_MISMATCH`, `MIGRATION_LEDGER_CHECKSUM_MISMATCH`, `MIGRATION_LEDGER_OWNER_MISMATCH`, `MIGRATION_LEDGER_UNOWNED_MIGRATION`, `MIGRATION_LEDGER_BUDGET_MISSING`, `MIGRATION_LEDGER_BUDGET_INVALID`, `MIGRATION_LEDGER_TABLE_UNLISTED`, `MIGRATION_LEDGER_DUPLICATE_DECLARATION`.
