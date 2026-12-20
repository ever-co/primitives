# Migration ownership

A release has one ordered history. Each participating product declares its complete list of logical table names. The ledger validates declarations and plans in memory. It does not open a database, run SQL or grant permission to alter any deployment.

## Input rules

- A product starts with a lowercase ASCII letter. It may contain lowercase letters, digits and single internal hyphens. A table or concept also starts with a lowercase letter and permits underscores in place of hyphens. Each name is at most 63 bytes. These logical identifiers form a portable subset of physical database names.
- A release must have at least one product. Two declarations for one product or one table claimed by different products are refused. Repeating a table inside one list has no effect.
- A migration contains a unique integer order from 0 through 9007199254740991, its product, a nonempty table list, a kind, a 64-character lowercase hexadecimal checksum and a row budget from 1 through 9007199254740991. The host supplies the checksum and enforces the budget. Orders may have gaps. A ledger order is independent of the host migration timestamp.
- The supported kinds are `create-table`, `add-column`, `alter-column`, `add-index`, `backfill` and `drop-table`. The ID joins the order padded to at least six digits, the product and kind with hyphens.

## Ownership checks

Register a concept to reserve its exact name and names starting with the concept plus an underscore. Every matching concept must agree with the owner. A new mapping cannot contradict an accepted migration. A pattern warning is informational. Only an explicit table list grants ownership.

Validate the product and order, then inspect the sorted, distinct names. For each table check concept conflicts, existing table owners and the product's declaration, in that order. Validate the entire entry before recording any table or migration. A rejected operation leaves the ledger unchanged. Read models derive from accepted entries and expose no mutable internal collections.

## Applied history

Compare applied records with the sorted plan from the beginning. An unknown order is `MIGRATION_LEDGER_UNOWNED_MIGRATION`. A known order at the wrong position is `MIGRATION_LEDGER_HISTORY_MISMATCH`. Check checksum and product next. An accepted prefix returns only the unapplied suffix. A complete prefix returns an empty list.

## Shared examples

[The fixture](vectors/ledger.json) creates a fresh ledger for each case. Register steps supply order, product, tables, expected refusal or null, and optional budget and checksum. Defaults are one row, 64 lowercase a characters and the create-table kind. Map steps supply concept, product and expected refusal or null. History steps supply applied orders and the expected missing orders or refusal. The optional fourth value corrupts a checksum or owner. Refusals omit the common `MIGRATION_LEDGER_` prefix.
