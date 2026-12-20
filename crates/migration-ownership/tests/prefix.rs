// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_migration_ownership::{
    Applied, Kind, Ledger, LedgerError, Migration, Product, ProductClaim,
};

fn migration(order: i64, product: &Product, table: &str) -> Result<Migration, LedgerError> {
    Migration::new(
        order,
        product.clone(),
        &[table],
        Kind::CreateTable,
        &"a".repeat(64),
        Some(10),
    )
}

#[test]
fn skipped_orders_are_not_a_valid_prefix() -> Result<(), LedgerError> {
    let owner = Product::new("store")?;
    let mut ledger = Ledger::new(&[ProductClaim::new(owner.clone(), &["stock"])?])?;
    for order in [9, 2, 5] {
        ledger.register(migration(order, &owner, "stock")?)?;
    }
    let record = |order| Applied {
        order,
        product: owner.clone(),
        checksum: "a".repeat(64),
    };
    for records in [
        vec![record(5)],
        vec![record(2), record(9)],
        vec![record(2), record(2)],
    ] {
        assert_eq!(
            ledger.missing(&records).err(),
            Some(LedgerError::HistoryMismatch)
        );
    }
    assert_eq!(ledger.missing(&[record(2), record(5)])?[0].order(), 9);
    assert_eq!(
        ledger.missing(&[record(42)]).err(),
        Some(LedgerError::UnownedMigration)
    );
    Ok(())
}

#[test]
fn mapping_a_concept_cannot_invalidate_accepted_entries() -> Result<(), LedgerError> {
    let a = Product::new("store")?;
    let b = Product::new("dispatch")?;
    let mut ledger = Ledger::new(&[
        ProductClaim::new(a.clone(), &["stock_item"])?,
        ProductClaim::new(b.clone(), &["parcel"])?,
    ])?;
    ledger.register(migration(1, &a, "stock_item")?)?;
    assert_eq!(
        ledger.map_concept("stock", &b),
        Err(LedgerError::ConceptClaimConflict)
    );
    ledger.map_concept("stock", &a)?;
    Ok(())
}

#[test]
fn a_second_matching_concept_cannot_be_ignored() -> Result<(), LedgerError> {
    let a = Product::new("store")?;
    let b = Product::new("dispatch")?;
    let mut ledger = Ledger::new(&[
        ProductClaim::new(a.clone(), &["stock_item_tags"])?,
        ProductClaim::new(b.clone(), &["parcel"])?,
    ])?;
    ledger.map_concept("stock", &a)?;
    ledger.map_concept("stock_item", &b)?;
    assert_eq!(
        ledger.register(migration(1, &a, "stock_item_tags")?),
        Err(LedgerError::ConceptClaimConflict)
    );
    assert!(ledger.owner_of_migration(1).is_none());
    assert!(ledger.owner_of_table("stock_item_tags").is_none());
    Ok(())
}
