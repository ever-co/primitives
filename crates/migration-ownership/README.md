# ever-migration-ownership

Verify a release plan and derive the pending migrations before the host makes any database changes.

```rust
use ever_migration_ownership::{Kind, Ledger, Migration, Product, ProductClaim};

let owner = Product::new("store")?;
let mut ledger = Ledger::new(&[ProductClaim::new(owner.clone(), &["stock_item"])?])?;
ledger.map_concept("stock", &owner)?;
ledger.register(Migration::new(
    2, owner, &["stock_item"], Kind::CreateTable, &"a".repeat(64), Some(50),
)?)?;
assert_eq!(ledger.missing(&[])?.len(), 1);
# Ok::<(), ever_migration_ownership::LedgerError>(())
```

The example uses a fixture checksum. The host supplies the real checksum, obtains the release lock and applies the verified suffix within the declared row budgets. See [the contract](../../spec/migration-ownership/README.md) for validation rules.
