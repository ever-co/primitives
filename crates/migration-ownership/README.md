# ever-migration-ownership

Say which product owns each migration and each table, from the release descriptors themselves.

```rust
use ever_migration_ownership::{Kind, Ledger, Migration, Product, ProductClaim};

let claims = [
    ProductClaim::new(Product::gauzy(), &["company", "invoice"])?,
    ProductClaim::new(Product::demand(), &["order", "order_line"])?,
];
let mut ledger = Ledger::new(&claims)?;
ledger.map_concept("order", &Product::demand())?;
ledger.register(Migration::new(1, Product::gauzy(), &["company"], Kind::CreateTable, &"0".repeat(64), Some(120))?)?;
assert_eq!(ledger.owner_of_table("company").map(Product::as_str), Some("gauzy"));
let owed = ledger.missing(&[])?;
assert_eq!(owed.iter().map(Migration::order).collect::<Vec<i64>>(), vec![1]);
# Ok::<(), ever_migration_ownership::LedgerError>(())
```

Read the [published contract](../../spec/migration-ownership/README.md) first. Each product declares the complete list of tables it owns, so a table nobody declared is refused as `MIGRATION_LEDGER_TABLE_UNLISTED` even when its name looks like the owner's pattern; `pattern_warning` is the lint text for that near-miss, never the rule. Every migration declares its own mutation budget, and `None` is refused as `MIGRATION_LEDGER_BUDGET_MISSING` rather than filled in from a global default. `report` and `missing` are derived views built from the descriptors alone; the ledger is never a second list someone maintains. Handle refusals by `LedgerError::code`.
