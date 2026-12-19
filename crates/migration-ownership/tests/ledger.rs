// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

//! Conformance for the migration ledger.
//!
//! Every expectation quotes a published decision or a published rule of the crate this ledger must
//! interoperate with, never the code under test:
//! - `workspace/projects/ever-primitives/build/adr/007-shared-schema.md:5`: "A co-installed Gauzy,
//!   Teams and Demand deployment uses one database with unprefixed tables. Each table has one owner.
//!   A shared concept such as warehouse, product, order or identity maps to one module and one table
//!   set."
//! - `adr/007-shared-schema.md:7`: "The release operator obtains a database-scoped lock, verifies the
//!   migration ledger and checksums, runs missing migrations in order once … They never run their own
//!   migration histories."
//! - `adr/007-shared-schema.md:9`: "Test concurrent starters, an altered migration checksum,
//!   interrupted work, incompatible readers, a pending order with reservations, a held worker lease and
//!   a duplicate callback. Require a second run to produce zero changes. Block incompatible writers and
//!   retain evidence for operator review."
//! - `adr/008-rust-modules.md:15`: "An installation has one schema history and one migration owner per
//!   table under ADR-007."
//! - `modules/crates/migrations/src/lib.rs:89-101` (the published descriptor rules this ledger must
//!   agree with): an owner "first().is_ascii_lowercase()" and `-`-separated runs of lowercase letters
//!   and digits; a checksum of 64 lowercase hex digits; a timestamp inside `1..=9007199254740991`.

use ever_migration_ownership::{
    Applied, Kind, Ledger, LedgerError, Migration, Product, ProductClaim,
};
use ever_mutation_budget::MAX_BUDGET;

type Failure = Box<dyn std::error::Error>;

/// Every migration in these cases declares what it may mutate; see `a_migration_that_declares_no_budget_is_refused`.
const BUDGET: i128 = 120;

fn checksum() -> String {
    "0".repeat(64)
}

fn release() -> Ledger {
    let claims = [
        ProductClaim::new(Product::gauzy(), &["company", "company_note", "invoice"]),
        ProductClaim::new(
            Product::teams(),
            &["project", "invoice_line", "warehouse_zone"],
        ),
        ProductClaim::new(Product::demand(), &["order", "order_line", "warehouse"]),
    ]
    .into_iter()
    .map(|claim| claim.unwrap_or_else(|error| panic!("{error}")))
    .collect::<Vec<ProductClaim>>();
    Ledger::new(&claims).unwrap_or_else(|error| panic!("{error}"))
}

#[test]
fn every_migration_names_its_product_and_every_table_its_owner() -> Result<(), Failure> {
    // ADR-007:5 "Each table has one owner."
    let mut ledger = release();
    ledger.register(Migration::new(
        1,
        Product::gauzy(),
        &["company"],
        Kind::CreateTable,
        &checksum(),
        Some(BUDGET),
    )?)?;
    ledger.register(Migration::new(
        2,
        Product::demand(),
        &["order", "order_line"],
        Kind::CreateTable,
        &checksum(),
        Some(BUDGET),
    )?)?;

    assert_eq!(
        ledger.owner_of_migration(1).map(Product::as_str),
        Some("gauzy"),
        "the ledger must name which product owns a migration"
    );
    assert_eq!(
        ledger.owner_of_migration(2).map(Product::as_str),
        Some("demand")
    );
    assert_eq!(
        ledger.owner_of_table("order_line").map(Product::as_str),
        Some("demand")
    );
    assert_eq!(ledger.owner_of_table("unclaimed"), None);
    assert_eq!(
        ledger.tables_of(&Product::demand()),
        vec!["order".to_owned(), "order_line".to_owned()]
    );
    assert_eq!(
        ledger.tables_of(&Product::gauzy()),
        vec!["company".to_owned()]
    );
    Ok(())
}

#[test]
fn a_second_owner_for_one_table_is_refused() -> Result<(), Failure> {
    // ADR-007:5 "Each table has one owner."; ADR-008:15 "one migration owner per table".
    let mut ledger = release();
    ledger.register(Migration::new(
        1,
        Product::demand(),
        &["warehouse"],
        Kind::CreateTable,
        &checksum(),
        Some(BUDGET),
    )?)?;
    let clash = Migration::new(
        2,
        Product::gauzy(),
        &["warehouse"],
        Kind::CreateTable,
        &checksum(),
        Some(BUDGET),
    )?;
    assert_eq!(ledger.register(clash), Err(LedgerError::TableClaimConflict));
    assert_eq!(
        ledger.owner_of_table("warehouse").map(Product::as_str),
        Some("demand"),
        "a refused claim must not move the owner"
    );
    assert_eq!(ledger.owner_of_migration(2), None);
    Ok(())
}

#[test]
fn a_shared_concept_belongs_to_one_module_and_table_set() -> Result<(), Failure> {
    // ADR-007:5 "A shared concept such as warehouse, product, order or identity maps to one module and
    // one table set."
    let mut ledger = release();
    ledger.map_concept("warehouse", &Product::demand())?;
    ledger.register(Migration::new(
        1,
        Product::demand(),
        &["warehouse"],
        Kind::CreateTable,
        &checksum(),
        Some(BUDGET),
    )?)?;
    assert_eq!(
        ledger.register(Migration::new(
            2,
            Product::teams(),
            &["warehouse_zone"],
            Kind::AddColumn,
            &checksum(),
            Some(BUDGET),
        )?),
        Err(LedgerError::ConceptClaimConflict),
        "the second product cannot touch the mapped table set"
    );
    // Re-mapping the same concept to the same product is not a conflict.
    ledger.map_concept("warehouse", &Product::demand())?;
    assert_eq!(
        ledger.map_concept("warehouse", &Product::teams()),
        Err(LedgerError::ConceptClaimConflict)
    );
    Ok(())
}

#[test]
fn only_the_products_in_the_coordinated_release_may_register() -> Result<(), Failure> {
    let mut ledger = release();
    let outsider = Product::new("works").unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        ledger.register(Migration::new(
            1,
            outsider.clone(),
            &["order"],
            Kind::CreateTable,
            &checksum(),
            Some(BUDGET),
        )?),
        Err(LedgerError::ProductNotAllowed)
    );
    assert_eq!(
        ledger.map_concept("order", &outsider),
        Err(LedgerError::ProductNotAllowed)
    );
    // ADR-007 covers Gauzy, Teams and Demand; Works "use their own stores".
    assert_eq!(
        Ledger::new(&[]).err(),
        Some(LedgerError::MissingProduct),
        "a ledger with no product cannot name an owner"
    );
    Ok(())
}

#[test]
fn one_order_in_the_shared_history_takes_one_migration() -> Result<(), Failure> {
    // ADR-007:7 "runs missing migrations in order once".
    let mut ledger = release();
    ledger.register(Migration::new(
        7,
        Product::gauzy(),
        &["invoice"],
        Kind::AddColumn,
        &checksum(),
        Some(BUDGET),
    )?)?;
    assert_eq!(
        ledger.register(Migration::new(
            7,
            Product::teams(),
            &["invoice_line"],
            Kind::AddColumn,
            &checksum(),
            Some(BUDGET),
        )?),
        Err(LedgerError::DuplicateOrder)
    );
    assert_eq!(
        ledger.owner_of_migration(7).map(Product::as_str),
        Some("gauzy")
    );
    Ok(())
}

#[test]
fn a_second_run_owes_nothing() -> Result<(), Failure> {
    // ADR-007:9 "Require a second run to produce zero changes."
    let mut ledger = release();
    for (order, product, table) in [
        (1, Product::gauzy(), "company"),
        (2, Product::demand(), "order"),
        (3, Product::teams(), "project"),
    ] {
        ledger.register(Migration::new(
            order,
            product.clone(),
            &[table],
            Kind::CreateTable,
            &checksum(),
            Some(BUDGET),
        )?)?;
    }
    let applied: Vec<Applied> = [
        (1, Product::gauzy()),
        (2, Product::demand()),
        (3, Product::teams()),
    ]
    .into_iter()
    .map(|(order, product)| Applied {
        order,
        product,
        checksum: checksum(),
    })
    .collect();

    let first_run = ledger.missing(&[])?;
    assert_eq!(
        first_run.iter().map(Migration::order).collect::<Vec<i64>>(),
        vec![1, 2, 3],
        "the missing migrations come back in history order"
    );
    assert!(
        ledger.missing(&applied)?.is_empty(),
        "the second run must produce zero changes"
    );
    let partial: Vec<Applied> = applied.into_iter().take(2).collect();
    let owed = ledger.missing(&partial)?;
    assert_eq!(
        owed.iter().map(Migration::order).collect::<Vec<i64>>(),
        vec![3]
    );
    assert_eq!(owed[0].product(), &Product::teams());
    Ok(())
}

#[test]
fn an_altered_checksum_is_reported() -> Result<(), Failure> {
    // ADR-007:9 "an altered migration checksum".
    let mut ledger = release();
    ledger.register(Migration::new(
        1,
        Product::gauzy(),
        &["company"],
        Kind::AddColumn,
        &checksum(),
        Some(BUDGET),
    )?)?;
    let altered = Applied {
        order: 1,
        product: Product::gauzy(),
        checksum: "1".repeat(64),
    };
    assert_eq!(
        ledger.missing(&[altered]),
        Err(LedgerError::ChecksumMismatch)
    );
    Ok(())
}

#[test]
fn an_incompatible_writer_is_blocked() -> Result<(), Failure> {
    // ADR-007:9 "Block incompatible writers."
    let mut ledger = release();
    ledger.register(Migration::new(
        1,
        Product::gauzy(),
        &["company"],
        Kind::AddColumn,
        &checksum(),
        Some(BUDGET),
    )?)?;
    ledger.register(Migration::new(
        2,
        Product::gauzy(),
        &["company_note"],
        Kind::AddColumn,
        &checksum(),
        Some(BUDGET),
    )?)?;
    let wrong_writer = Applied {
        order: 1,
        product: Product::demand(),
        checksum: checksum(),
    };
    assert_eq!(
        ledger.missing(&[wrong_writer]),
        Err(LedgerError::OwnerMismatch)
    );
    let unowned = Applied {
        order: 9,
        product: Product::gauzy(),
        checksum: checksum(),
    };
    assert_eq!(
        ledger.missing(&[unowned]),
        Err(LedgerError::UnownedMigration)
    );
    let out_of_order = vec![
        Applied {
            order: 2,
            product: Product::gauzy(),
            checksum: checksum(),
        },
        Applied {
            order: 1,
            product: Product::gauzy(),
            checksum: checksum(),
        },
    ];
    assert_eq!(
        ledger.missing(&out_of_order),
        Err(LedgerError::HistoryMismatch)
    );
    Ok(())
}

#[test]
fn the_report_is_the_evidence_kept_for_operator_review() -> Result<(), Failure> {
    // ADR-007:9 "retain evidence for operator review".
    let mut ledger = release();
    ledger.register(Migration::new(
        1,
        Product::demand(),
        &["warehouse"],
        Kind::CreateTable,
        &checksum(),
        Some(BUDGET),
    )?)?;
    let report = ledger.report();
    assert!(
        report.contains("table warehouse owned by demand"),
        "{report}"
    );
    assert!(report.contains("migration 1 owned by demand"), "{report}");
    assert!(report.contains("gauzy"), "{report}");
    let migration = ledger
        .plan_for(&Product::demand())
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("demand owns one migration"));
    assert!(
        migration.id().contains("demand"),
        "the descriptor id must name its product: {}",
        migration.id()
    );
    assert_eq!(migration.id(), "000001-demand-create-table");
    Ok(())
}

#[test]
fn descriptors_follow_the_rules_the_migrations_crate_already_applies() -> Result<(), Failure> {
    // modules/crates/migrations/src/lib.rs:89-101: owner is a lowercase slug, the checksum is 64
    // lowercase hex digits, the ordering value stays inside the safe integer bound.
    assert_eq!(Product::new("Gauzy").err(), Some(LedgerError::InvalidName));
    assert_eq!(
        Product::new("1demand").err(),
        Some(LedgerError::InvalidName)
    );
    assert_eq!(Product::new("gauzy-").err(), Some(LedgerError::InvalidName));
    assert_eq!(
        Product::new("gauzy_2").err(),
        Some(LedgerError::InvalidName)
    );
    assert!(
        Product::new("teams-2").is_ok(),
        "a lowercase slug may carry a version"
    );
    assert_eq!(
        Product::new("teams--2").err(),
        Some(LedgerError::InvalidName)
    );
    assert!(Product::new("demand2").is_ok());

    let short = "0".repeat(63);
    let upper = "A".repeat(64);
    assert_eq!(
        Migration::new(
            1,
            Product::gauzy(),
            &["company"],
            Kind::AddColumn,
            &short,
            Some(BUDGET)
        )
        .err(),
        Some(LedgerError::InvalidChecksum)
    );
    assert_eq!(
        Migration::new(
            1,
            Product::gauzy(),
            &["company"],
            Kind::AddColumn,
            &upper,
            Some(BUDGET)
        )
        .err(),
        Some(LedgerError::InvalidChecksum)
    );
    assert_eq!(
        Migration::new(
            -1,
            Product::gauzy(),
            &["company"],
            Kind::AddColumn,
            &checksum(),
            Some(BUDGET)
        )
        .err(),
        Some(LedgerError::InvalidOrder)
    );
    // A table name is a SQL identifier in the shared schema: no schema prefix, no uppercase, no
    // separator inside one name (`quote_identifier_for` rejects a dot as well).
    assert_eq!(
        Migration::new(
            1,
            Product::gauzy(),
            &["public.company"],
            Kind::AddColumn,
            &checksum(),
            Some(BUDGET)
        )
        .err(),
        Some(LedgerError::InvalidName)
    );
    assert_eq!(
        Migration::new(
            1,
            Product::gauzy(),
            &["Company"],
            Kind::AddColumn,
            &checksum(),
            Some(BUDGET)
        )
        .err(),
        Some(LedgerError::InvalidName)
    );
    assert_eq!(
        Migration::new(
            1,
            Product::gauzy(),
            &[],
            Kind::AddColumn,
            &checksum(),
            Some(BUDGET)
        )
        .err(),
        Some(LedgerError::InvalidName),
        "a migration that touches no table cannot be checked for ownership"
    );
    Ok(())
}
#[test]
fn a_migration_that_declares_no_budget_is_refused() {
    // L-8 in LEAD-DECISIONS.md: "Every migration declares its own mutation budget; there is no
    // ambient default … CI refuses a migration with no declared budget."
    assert_eq!(
        Migration::new(
            1,
            Product::gauzy(),
            &["company"],
            Kind::AddColumn,
            &checksum(),
            None
        )
        .err(),
        Some(LedgerError::MissingBudget),
        "a descriptor that states no budget must be refused, not given a default"
    );
    assert_eq!(
        Migration::new(
            1,
            Product::gauzy(),
            &["company"],
            Kind::AddColumn,
            &checksum(),
            Some(0)
        )
        .err(),
        Some(LedgerError::InvalidBudget),
        "a budget of zero rows is not a declared budget"
    );
    assert_eq!(
        Migration::new(
            1,
            Product::gauzy(),
            &["company"],
            Kind::AddColumn,
            &checksum(),
            Some(MAX_BUDGET + 1)
        )
        .err(),
        Some(LedgerError::InvalidBudget),
        "a declared budget must stay inside the reportable bound"
    );
    let declared = Migration::new(
        1,
        Product::gauzy(),
        &["company"],
        Kind::AddColumn,
        &checksum(),
        Some(MAX_BUDGET),
    )
    .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(declared.budget(), MAX_BUDGET);
}

#[test]
fn an_unlisted_table_under_a_mapped_concept_is_refused() -> Result<(), Failure> {
    // L-11 in LEAD-DECISIONS.md: "A `warehouse` -> `warehouse_*` convention passes the common case
    // and misses exactly the case that damages another product."
    let claims = [
        ProductClaim::new(Product::gauzy(), &["warehouse", "warehouse_stock"]),
        ProductClaim::new(Product::demand(), &["order"]),
    ]
    .into_iter()
    .map(|claim| claim.unwrap_or_else(|error| panic!("{error}")))
    .collect::<Vec<ProductClaim>>();
    let mut ledger = Ledger::new(&claims).unwrap_or_else(|error| panic!("{error}"));
    ledger.map_concept("warehouse", &Product::gauzy())?;

    // The declared table passes, so the refusal below is about the list and not about the name.
    ledger.register(Migration::new(
        1,
        Product::gauzy(),
        &["warehouse_stock"],
        Kind::AddColumn,
        &checksum(),
        Some(BUDGET),
    )?)?;

    // `warehouse_imports` is under the `warehouse` concept Gauzy owns and looks like its own table.
    // A naming convention would have accepted it; the declared list does not.
    let refused = ledger
        .register(Migration::new(
            2,
            Product::gauzy(),
            &["warehouse_imports"],
            Kind::CreateTable,
            &checksum(),
            Some(BUDGET),
        )?)
        .err()
        .unwrap_or_else(|| panic!("an undeclared table must be refused"));
    assert_eq!(refused, LedgerError::TableUnlisted);
    assert_eq!(
        refused.code(),
        "MIGRATION_LEDGER_TABLE_UNLISTED",
        "the refusal carries a stable code"
    );
    assert!(ledger.owner_of_table("warehouse_imports").is_none());
    let warning = ledger
        .pattern_warning(&Product::gauzy(), "warehouse_imports")
        .unwrap_or_else(|| {
            panic!("a pattern match is the warning a convention would have called a pass")
        });
    assert!(
        warning.contains("a naming convention would have accepted it"),
        "{warning}"
    );
    assert!(
        warning.contains("declare it explicitly"),
        "the warning must say what to do about it"
    );
    assert_eq!(
        ledger.pattern_warning(&Product::gauzy(), "invoice_line"),
        None,
        "a name that matches no pattern of this product is not a warning"
    );
    Ok(())
}

#[test]
fn two_products_declaring_one_table_is_refused_before_any_migration_runs() {
    let claims = [
        ProductClaim::new(Product::gauzy(), &["warehouse"]),
        ProductClaim::new(Product::demand(), &["warehouse"]),
    ]
    .into_iter()
    .map(|claim| claim.unwrap_or_else(|error| panic!("{error}")))
    .collect::<Vec<ProductClaim>>();
    assert_eq!(
        Ledger::new(&claims).err(),
        Some(LedgerError::DuplicateDeclaration),
        "two products cannot both declare one table as their own"
    );
}
