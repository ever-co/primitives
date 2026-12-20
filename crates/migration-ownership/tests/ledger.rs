// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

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

fn fixture_product(name: &str) -> Product {
    Product::new(name).unwrap_or_else(|error| panic!("{error}"))
}

fn release() -> Ledger {
    let claims = [
        ProductClaim::new(
            fixture_product("accounts"),
            &["company", "company_note", "invoice"],
        ),
        ProductClaim::new(
            fixture_product("projects"),
            &["project", "invoice_line", "warehouse_zone"],
        ),
        ProductClaim::new(
            fixture_product("store"),
            &["order", "order_line", "warehouse"],
        ),
    ]
    .into_iter()
    .map(|claim| claim.unwrap_or_else(|error| panic!("{error}")))
    .collect::<Vec<ProductClaim>>();
    Ledger::new(&claims).unwrap_or_else(|error| panic!("{error}"))
}

#[test]
fn every_migration_names_its_product_and_every_table_its_owner() -> Result<(), Failure> {
    let mut ledger = release();
    ledger.register(Migration::new(
        1,
        fixture_product("accounts"),
        &["company"],
        Kind::CreateTable,
        &checksum(),
        Some(BUDGET),
    )?)?;
    ledger.register(Migration::new(
        2,
        fixture_product("store"),
        &["order", "order_line"],
        Kind::CreateTable,
        &checksum(),
        Some(BUDGET),
    )?)?;

    assert_eq!(
        ledger.owner_of_migration(1).map(Product::as_str),
        Some("accounts"),
        "the ledger must name which product owns a migration"
    );
    assert_eq!(
        ledger.owner_of_migration(2).map(Product::as_str),
        Some("store")
    );
    assert_eq!(
        ledger.owner_of_table("order_line").map(Product::as_str),
        Some("store")
    );
    assert_eq!(ledger.owner_of_table("unclaimed"), None);
    assert_eq!(
        ledger.tables_of(&fixture_product("store")),
        vec!["order".to_owned(), "order_line".to_owned()]
    );
    assert_eq!(
        ledger.tables_of(&fixture_product("accounts")),
        vec!["company".to_owned()]
    );
    Ok(())
}

#[test]
fn a_second_owner_for_one_table_is_refused() -> Result<(), Failure> {
    let mut ledger = release();
    ledger.register(Migration::new(
        1,
        fixture_product("store"),
        &["warehouse"],
        Kind::CreateTable,
        &checksum(),
        Some(BUDGET),
    )?)?;
    let clash = Migration::new(
        2,
        fixture_product("accounts"),
        &["warehouse"],
        Kind::CreateTable,
        &checksum(),
        Some(BUDGET),
    )?;
    assert_eq!(ledger.register(clash), Err(LedgerError::TableClaimConflict));
    assert_eq!(
        ledger.owner_of_table("warehouse").map(Product::as_str),
        Some("store"),
        "a refused claim must not move the owner"
    );
    assert_eq!(ledger.owner_of_migration(2), None);
    Ok(())
}

#[test]
fn a_shared_concept_belongs_to_one_module_and_table_set() -> Result<(), Failure> {
    let mut ledger = release();
    ledger.map_concept("warehouse", &fixture_product("store"))?;
    ledger.register(Migration::new(
        1,
        fixture_product("store"),
        &["warehouse"],
        Kind::CreateTable,
        &checksum(),
        Some(BUDGET),
    )?)?;
    assert_eq!(
        ledger.register(Migration::new(
            2,
            fixture_product("projects"),
            &["warehouse_zone"],
            Kind::AddColumn,
            &checksum(),
            Some(BUDGET),
        )?),
        Err(LedgerError::ConceptClaimConflict),
        "the second product cannot touch the mapped table set"
    );
    ledger.map_concept("warehouse", &fixture_product("store"))?;
    assert_eq!(
        ledger.map_concept("warehouse", &fixture_product("projects")),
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
    assert_eq!(
        Ledger::new(&[]).err(),
        Some(LedgerError::MissingProduct),
        "a ledger with no product cannot name an owner"
    );
    Ok(())
}

#[test]
fn one_order_in_the_shared_history_takes_one_migration() -> Result<(), Failure> {
    let mut ledger = release();
    ledger.register(Migration::new(
        7,
        fixture_product("accounts"),
        &["invoice"],
        Kind::AddColumn,
        &checksum(),
        Some(BUDGET),
    )?)?;
    assert_eq!(
        ledger.register(Migration::new(
            7,
            fixture_product("projects"),
            &["invoice_line"],
            Kind::AddColumn,
            &checksum(),
            Some(BUDGET),
        )?),
        Err(LedgerError::DuplicateOrder)
    );
    assert_eq!(
        ledger.owner_of_migration(7).map(Product::as_str),
        Some("accounts")
    );
    Ok(())
}

#[test]
fn a_second_run_owes_nothing() -> Result<(), Failure> {
    let mut ledger = release();
    for (order, product, table) in [
        (1, fixture_product("accounts"), "company"),
        (2, fixture_product("store"), "order"),
        (3, fixture_product("projects"), "project"),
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
        (1, fixture_product("accounts")),
        (2, fixture_product("store")),
        (3, fixture_product("projects")),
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
    assert_eq!(owed[0].product(), &fixture_product("projects"));
    Ok(())
}

#[test]
fn an_altered_checksum_is_reported() -> Result<(), Failure> {
    let mut ledger = release();
    ledger.register(Migration::new(
        1,
        fixture_product("accounts"),
        &["company"],
        Kind::AddColumn,
        &checksum(),
        Some(BUDGET),
    )?)?;
    let altered = Applied {
        order: 1,
        product: fixture_product("accounts"),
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
    let mut ledger = release();
    ledger.register(Migration::new(
        1,
        fixture_product("accounts"),
        &["company"],
        Kind::AddColumn,
        &checksum(),
        Some(BUDGET),
    )?)?;
    ledger.register(Migration::new(
        2,
        fixture_product("accounts"),
        &["company_note"],
        Kind::AddColumn,
        &checksum(),
        Some(BUDGET),
    )?)?;
    let wrong_writer = Applied {
        order: 1,
        product: fixture_product("store"),
        checksum: checksum(),
    };
    assert_eq!(
        ledger.missing(&[wrong_writer]),
        Err(LedgerError::OwnerMismatch)
    );
    let unowned = Applied {
        order: 9,
        product: fixture_product("accounts"),
        checksum: checksum(),
    };
    assert_eq!(
        ledger.missing(&[unowned]),
        Err(LedgerError::UnownedMigration)
    );
    let out_of_order = vec![
        Applied {
            order: 2,
            product: fixture_product("accounts"),
            checksum: checksum(),
        },
        Applied {
            order: 1,
            product: fixture_product("accounts"),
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
    let mut ledger = release();
    ledger.register(Migration::new(
        1,
        fixture_product("store"),
        &["warehouse"],
        Kind::CreateTable,
        &checksum(),
        Some(BUDGET),
    )?)?;
    let report = ledger.report();
    assert!(
        report.contains("table warehouse owned by store"),
        "{report}"
    );
    assert!(report.contains("migration 1 owned by store"), "{report}");
    assert!(report.contains("accounts"), "{report}");
    let migration = ledger
        .plan_for(&fixture_product("store"))
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("store owns one migration"));
    assert!(
        migration.id().contains("store"),
        "the descriptor id must name its product: {}",
        migration.id()
    );
    assert_eq!(migration.id(), "000001-store-create-table");
    Ok(())
}

#[test]
fn descriptors_follow_the_rules_the_migrations_crate_already_applies() -> Result<(), Failure> {
    assert_eq!(
        Product::new("Accounts").err(),
        Some(LedgerError::InvalidName)
    );
    assert_eq!(Product::new("1store").err(), Some(LedgerError::InvalidName));
    assert_eq!(
        Product::new("accounts-").err(),
        Some(LedgerError::InvalidName)
    );
    assert_eq!(
        Product::new("accounts_2").err(),
        Some(LedgerError::InvalidName)
    );
    assert!(
        Product::new("projects-2").is_ok(),
        "a lowercase slug may carry a version"
    );
    assert_eq!(
        Product::new("projects--2").err(),
        Some(LedgerError::InvalidName)
    );
    assert!(Product::new("store2").is_ok());

    let short = "0".repeat(63);
    let upper = "A".repeat(64);
    assert_eq!(
        Migration::new(
            1,
            fixture_product("accounts"),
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
            fixture_product("accounts"),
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
            fixture_product("accounts"),
            &["company"],
            Kind::AddColumn,
            &checksum(),
            Some(BUDGET)
        )
        .err(),
        Some(LedgerError::InvalidOrder)
    );
    assert_eq!(
        Migration::new(
            1,
            fixture_product("accounts"),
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
            fixture_product("accounts"),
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
            fixture_product("accounts"),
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
    assert_eq!(
        Migration::new(
            1,
            fixture_product("accounts"),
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
            fixture_product("accounts"),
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
            fixture_product("accounts"),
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
        fixture_product("accounts"),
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
    let claims = [
        ProductClaim::new(
            fixture_product("accounts"),
            &["warehouse", "warehouse_stock"],
        ),
        ProductClaim::new(fixture_product("store"), &["order"]),
    ]
    .into_iter()
    .map(|claim| claim.unwrap_or_else(|error| panic!("{error}")))
    .collect::<Vec<ProductClaim>>();
    let mut ledger = Ledger::new(&claims).unwrap_or_else(|error| panic!("{error}"));
    ledger.map_concept("warehouse", &fixture_product("accounts"))?;

    ledger.register(Migration::new(
        1,
        fixture_product("accounts"),
        &["warehouse_stock"],
        Kind::AddColumn,
        &checksum(),
        Some(BUDGET),
    )?)?;

    let refused = ledger
        .register(Migration::new(
            2,
            fixture_product("accounts"),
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
        .pattern_warning(&fixture_product("accounts"), "warehouse_imports")
        .unwrap_or_else(|| {
            panic!("a pattern match is the warning a convention would have called a pass")
        });
    assert_eq!(
        warning,
        "warehouse_imports matches a name pattern of tables owned by accounts. Declare it explicitly."
    );
    assert_eq!(
        ledger.pattern_warning(&fixture_product("accounts"), "invoice_line"),
        None,
        "a name that matches no pattern of this product is not a warning"
    );
    Ok(())
}

#[test]
fn two_products_declaring_one_table_is_refused_before_any_migration_runs() {
    let claims = [
        ProductClaim::new(fixture_product("accounts"), &["warehouse"]),
        ProductClaim::new(fixture_product("store"), &["warehouse"]),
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
