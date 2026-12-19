# Changelog

## 0.1.0

Initial release. Say which product owns each migration and each table from the release descriptors themselves. Every
product declares the complete list of tables it owns, every migration states its order, product, tables, kind, its 64
lowercase hex checksum and its own mutation budget, and the ledger refuses what breaks that agreement before anything
runs: two products declaring one table (`MIGRATION_LEDGER_DUPLICATE_DECLARATION`), a migration touching a table its own
owner never declared (`MIGRATION_LEDGER_TABLE_UNLISTED`, with `pattern_warning` as the lint text beside the refusal and
never as the rule), a migration with no budget (`MIGRATION_LEDGER_BUDGET_MISSING`), a product outside the coordinated
release (`MIGRATION_LEDGER_PRODUCT_NOT_ALLOWED`), and an applied history that is not a prefix
(`MIGRATION_LEDGER_HISTORY_MISMATCH`), was run by another product (`MIGRATION_LEDGER_OWNER_MISMATCH`) or has different
bytes (`MIGRATION_LEDGER_CHECKSUM_MISMATCH`). `report`, `owner_of_table`, `owner_of_migration`, `tables_of`,
`declared_tables`, `plan_for` and `missing` are derived from those descriptors, never a second list.
