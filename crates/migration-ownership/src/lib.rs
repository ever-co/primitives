// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use ever_errors::{DomainError, ErrorDetails, InvalidError};
use ever_mutation_budget::MAX_BUDGET;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Largest exact order shared by both runtimes.
pub const MAX_ORDER: i64 = 9_007_199_254_740_991;

/// Maximum bytes in a logical table, concept or product name.
pub const MAX_NAME_BYTES: usize = 63;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LedgerError {
    /// Product, table or migration name rejected.
    InvalidName,
    /// Migration order outside `0` to [`MAX_ORDER`].
    InvalidOrder,
    /// Checksum is not 64 lowercase hex digits, the shape `ever-migrations` requires.
    InvalidChecksum,
    /// Two migrations claim the same order.
    DuplicateOrder,
    /// A migration was registered without naming a product.
    MissingProduct,
    /// A product outside the coordinated release set registered a migration.
    ProductNotAllowed,
    /// A table already has an owner, and it is not this product.
    TableClaimConflict,
    /// A concept maps to one module and table set, and this migration is outside it.
    ConceptClaimConflict,
    /// The applied history is not a prefix of the ledger, in ledger order.
    HistoryMismatch,
    /// A migration was applied with different bytes than the ledger records.
    ChecksumMismatch,
    /// A migration was applied by a product other than the one the ledger names.
    OwnerMismatch,
    /// A migration is present in the applied history that no product owns.
    UnownedMigration,
    /// A migration declared no mutation budget. This kit has no ambient budget to fall back on.
    MissingBudget,
    /// A declared budget is outside `1` to [`MAX_BUDGET`].
    InvalidBudget,
    /// A product touched a table that is not on the list that product declared for itself.
    TableUnlisted,
    /// Two products declared the same table as their own.
    DuplicateDeclaration,
}

impl LedgerError {
    /// Stable domain error code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidName => "MIGRATION_LEDGER_NAME_INVALID",
            Self::InvalidOrder => "MIGRATION_LEDGER_ORDER_INVALID",
            Self::InvalidChecksum => "MIGRATION_LEDGER_CHECKSUM_INVALID",
            Self::DuplicateOrder => "MIGRATION_LEDGER_DUPLICATE_ORDER",
            Self::MissingProduct => "MIGRATION_LEDGER_MISSING_PRODUCT",
            Self::ProductNotAllowed => "MIGRATION_LEDGER_PRODUCT_NOT_ALLOWED",
            Self::TableClaimConflict => "MIGRATION_LEDGER_TABLE_CLAIM_CONFLICT",
            Self::ConceptClaimConflict => "MIGRATION_LEDGER_CONCEPT_CLAIM_CONFLICT",
            Self::HistoryMismatch => "MIGRATION_LEDGER_HISTORY_MISMATCH",
            Self::ChecksumMismatch => "MIGRATION_LEDGER_CHECKSUM_MISMATCH",
            Self::OwnerMismatch => "MIGRATION_LEDGER_OWNER_MISMATCH",
            Self::UnownedMigration => "MIGRATION_LEDGER_UNOWNED_MIGRATION",
            Self::MissingBudget => "MIGRATION_LEDGER_BUDGET_MISSING",
            Self::InvalidBudget => "MIGRATION_LEDGER_BUDGET_INVALID",
            Self::TableUnlisted => "MIGRATION_LEDGER_TABLE_UNLISTED",
            Self::DuplicateDeclaration => "MIGRATION_LEDGER_DUPLICATE_DECLARATION",
        }
    }
}

impl fmt::Display for LedgerError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::InvalidName => "Expected a bounded migration, product or table name.",
            Self::InvalidOrder => "Expected a migration order inside the safe integer bound.",
            Self::InvalidChecksum => "Expected a 64-digit lowercase hex checksum.",
            Self::DuplicateOrder => "Two migrations claim the same order.",
            Self::MissingProduct => "A migration was registered without a product.",
            Self::ProductNotAllowed => {
                "A product outside the coordinated release registered a migration."
            }
            Self::TableClaimConflict => "This table already has another owner.",
            Self::ConceptClaimConflict => {
                "This migration is outside the module that owns the concept."
            }
            Self::HistoryMismatch => "The applied history is not a prefix of the ledger.",
            Self::ChecksumMismatch => "A migration was applied with different bytes than recorded.",
            Self::OwnerMismatch => "A migration was applied by a product other than its owner.",
            Self::UnownedMigration => "An applied migration has no owner in the ledger.",
            Self::MissingBudget => "A migration declared no mutation budget.",
            Self::InvalidBudget => "A declared mutation budget is outside the reportable bound.",
            Self::TableUnlisted => "A migration touched a table its product never declared.",
            Self::DuplicateDeclaration => "Two products declared the same table.",
        })
    }
}

impl std::error::Error for LedgerError {}

impl TryFrom<LedgerError> for DomainError {
    type Error = InvalidError;

    fn try_from(error: LedgerError) -> Result<Self, Self::Error> {
        Self::new(error.code(), error.to_string(), ErrorDetails::new())
    }
}

/// One product of the coordinated release.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Product(String);

impl Product {
    /// An owner name starts with
    /// a leading lowercase letter, then `-`-separated runs of lowercase letters and digits.
    pub fn new(name: &str) -> Result<Self, LedgerError> {
        let bytes = name.as_bytes();
        if bytes.is_empty()
            || bytes.len() > MAX_NAME_BYTES
            || !bytes.first().is_some_and(|byte| byte.is_ascii_lowercase())
            || !name.split('-').all(|part| {
                !part.is_empty()
                    && part
                        .bytes()
                        .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
            })
        {
            return Err(LedgerError::InvalidName);
        }
        Ok(Self(name.to_owned()))
    }

    /// The validated product name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Product {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(&self.0)
    }
}

/// What a migration does to the schema.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Creates a table.
    CreateTable,
    /// Adds a column.
    AddColumn,
    /// Changes a column, including its nullability.
    AlterColumn,
    /// Adds an index or constraint.
    AddIndex,
    /// Changes rows.
    BackfillData,
    /// Removes a table.
    DropTable,
}

impl fmt::Display for Kind {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::CreateTable => "create-table",
            Self::AddColumn => "add-column",
            Self::AlterColumn => "alter-column",
            Self::AddIndex => "add-index",
            Self::BackfillData => "backfill",
            Self::DropTable => "drop-table",
        })
    }
}

/// One release descriptor: the order, the product that owns it, the tables it touches and its bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Migration {
    order: i64,
    product: Product,
    tables: Vec<String>,
    kind: Kind,
    checksum: String,
    budget: i128,
}

impl Migration {
    /// Builds one descriptor. The checksum is the 64 hex digits the release manifest records, so a
    /// changed file is a different descriptor rather than a silent re-run.
    ///
    /// `budget` is what this migration may mutate, in row mutations. It is `Option` only so that an
    /// absent declaration is a refusal (`LedgerError::MissingBudget`) rather than an ambient default:
    /// a release that inherits a global cap either blocks a legitimate backfill mid-release or is set
    /// so high it never refuses anything.
    pub fn new(
        order: i64,
        product: Product,
        tables: &[&str],
        kind: Kind,
        checksum: &str,
        budget: Option<i128>,
    ) -> Result<Self, LedgerError> {
        if !(0..=MAX_ORDER).contains(&order) {
            return Err(LedgerError::InvalidOrder);
        }
        let Some(budget) = budget else {
            return Err(LedgerError::MissingBudget);
        };
        if !(1..=MAX_BUDGET).contains(&budget) {
            return Err(LedgerError::InvalidBudget);
        }
        if checksum.len() != 64
            || !checksum
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(LedgerError::InvalidChecksum);
        }
        let mut owned = Vec::with_capacity(tables.len());
        for table in tables {
            owned.push(validated_name(table)?);
        }
        if owned.is_empty() {
            return Err(LedgerError::InvalidName);
        }
        owned.sort();
        owned.dedup();
        Ok(Self {
            order,
            product,
            tables: owned,
            kind,
            checksum: checksum.to_owned(),
            budget,
        })
    }

    /// The order in the one shared history.
    #[must_use]
    pub const fn order(&self) -> i64 {
        self.order
    }

    /// The product the ledger says owns it.
    #[must_use]
    pub const fn product(&self) -> &Product {
        &self.product
    }

    /// Every table it touches, sorted.
    #[must_use]
    pub fn tables(&self) -> &[String] {
        &self.tables
    }

    /// What it does.
    #[must_use]
    pub const fn kind(&self) -> Kind {
        self.kind
    }

    /// The row mutations this migration declared that it may use.
    #[must_use]
    pub const fn budget(&self) -> i128 {
        self.budget
    }

    /// The recorded bytes.
    #[must_use]
    pub fn checksum(&self) -> &str {
        &self.checksum
    }

    /// The release-descriptor id `ever-migrations` stores, which names the product inside the id so a
    /// bare id string in a log already says who owns it.
    #[must_use]
    pub fn id(&self) -> String {
        format!("{:06}-{}-{}", self.order, self.product, self.kind)
    }
}

/// A migration the ledger recorded as applied, with who applied it and the bytes it recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Applied {
    /// Order applied.
    pub order: i64,
    /// Product that ran it.
    pub product: Product,
    /// Checksum the host recorded.
    pub checksum: String,
}

/// The ownership half of the migration ledger.
#[derive(Clone, Debug)]
pub struct Ledger {
    allowed: Vec<Product>,
    declared: BTreeMap<String, BTreeSet<String>>,
    migrations: BTreeMap<i64, Migration>,
    owners: BTreeMap<String, Product>,
    concepts: BTreeMap<String, Product>,
}

/// One product of the coordinated release and the complete list of tables it owns.
///
/// Only explicit declarations grant access. See [`Ledger::pattern_warning`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProductClaim {
    /// The product taking part in the release.
    product: Product,
    tables: Vec<String>,
}

impl ProductClaim {
    /// Declares one product and every table it owns. An empty list is accepted: a product may own no
    /// table, and then every migration it registers must touch none of the tables it did not declare,
    /// which is the refusal [`Ledger::register`] applies.
    pub fn new(product: Product, tables: &[&str]) -> Result<Self, LedgerError> {
        let mut declared = Vec::with_capacity(tables.len());
        for table in tables {
            declared.push(validated_name(table)?);
        }
        declared.sort();
        declared.dedup();
        Ok(Self {
            product,
            tables: declared,
        })
    }

    /// The product this claim belongs to.
    #[must_use]
    pub const fn product(&self) -> &Product {
        &self.product
    }

    /// The tables this product declared, sorted.
    #[must_use]
    pub fn tables(&self) -> &[String] {
        &self.tables
    }
}

impl Ledger {
    /// A ledger for the named coordinated release, built from what each product declared.
    ///
    /// An empty product list is refused by [`LedgerError::MissingProduct`]: a ledger that names no
    /// product cannot name an owner. Two products declaring the same table is
    /// [`LedgerError::DuplicateDeclaration`] at construction, before any migration is registered.
    pub fn new(claims: &[ProductClaim]) -> Result<Self, LedgerError> {
        if claims.is_empty() {
            return Err(LedgerError::MissingProduct);
        }
        let mut allowed: Vec<Product> = claims.iter().map(|claim| claim.product.clone()).collect();
        allowed.sort();
        allowed.dedup();
        if allowed.len() != claims.len() {
            return Err(LedgerError::DuplicateDeclaration);
        }
        let mut declared: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut claimed: BTreeMap<String, String> = BTreeMap::new();
        for claim in claims {
            let list = declared
                .entry(claim.product.as_str().to_owned())
                .or_default();
            for table in &claim.tables {
                if claimed
                    .get(table)
                    .is_some_and(|owner| *owner != claim.product.as_str())
                    || !list.insert(table.clone())
                {
                    return Err(LedgerError::DuplicateDeclaration);
                }
                claimed.insert(table.clone(), claim.product.as_str().to_owned());
            }
        }
        Ok(Self {
            allowed,
            declared,
            migrations: BTreeMap::new(),
            owners: BTreeMap::new(),
            concepts: BTreeMap::new(),
        })
    }

    /// The products this release runs.
    #[must_use]
    pub fn products(&self) -> &[Product] {
        &self.allowed
    }

    /// Map a concept without contradicting previously accepted migrations.
    pub fn map_concept(&mut self, concept: &str, product: &Product) -> Result<(), LedgerError> {
        let name = validated_name(concept)?;
        self.require_allowed(product)?;
        if let Some(previous) = self.concepts.get(&name) {
            if previous != product {
                return Err(LedgerError::ConceptClaimConflict);
            }
            return Ok(());
        }
        if self
            .owners
            .iter()
            .any(|(table, owner)| owner != product && under_concept(table, &name))
        {
            return Err(LedgerError::ConceptClaimConflict);
        }
        self.concepts.insert(name, product.clone());
        Ok(())
    }

    /// Records one migration and the tables its product says it touches.
    ///
    /// Validate every table before recording any ownership or history.
    pub fn register(&mut self, migration: Migration) -> Result<(), LedgerError> {
        self.require_allowed(migration.product())?;
        if self.migrations.contains_key(&migration.order()) {
            return Err(LedgerError::DuplicateOrder);
        }
        for table in migration.tables() {
            if self.concepts.iter().any(|(concept, owner)| {
                owner != migration.product() && under_concept(table, concept)
            }) {
                return Err(LedgerError::ConceptClaimConflict);
            }
            if let Some(previous) = self.owners.get(table)
                && *previous != *migration.product()
            {
                return Err(LedgerError::TableClaimConflict);
            }
            if !self.declared[migration.product().as_str()].contains(table) {
                return Err(LedgerError::TableUnlisted);
            }
        }
        for table in migration.tables() {
            self.owners
                .entry(table.clone())
                .or_insert_with(|| migration.product().clone());
        }
        self.migrations.insert(migration.order(), migration);
        Ok(())
    }

    /// Which product owns this order in the shared history.
    #[must_use]
    pub fn owner_of_migration(&self, order: i64) -> Option<&Product> {
        self.migrations.get(&order).map(Migration::product)
    }

    /// Which product owns this table.
    #[must_use]
    pub fn owner_of_table(&self, table: &str) -> Option<&Product> {
        self.owners.get(table)
    }

    /// Every table this product owns, sorted.
    #[must_use]
    pub fn tables_of(&self, product: &Product) -> Vec<String> {
        self.owners
            .iter()
            .filter(|(_, owner)| *owner == product)
            .map(|(table, _)| table.clone())
            .collect()
    }

    /// The tables this product declared, sorted.
    #[must_use]
    pub fn declared_tables(&self, product: &Product) -> Vec<String> {
        self.declared
            .get(product.as_str())
            .map(|list| list.iter().cloned().collect())
            .unwrap_or_default()
    }

    /// The lint warning a naming convention would have accepted instead of refusing.
    ///
    /// `warehouse_imports` looks like the `warehouse_*` set that belongs to a product, and a
    /// convention would have let it through. The kit refuses it as [`LedgerError::TableUnlisted`] and
    /// this is what a release check prints beside the refusal so an omitted declaration reads as
    /// what it is: a table nobody declared, not a table the convention owns.
    #[must_use]
    pub fn pattern_warning(&self, product: &Product, table: &str) -> Option<String> {
        let list = self.declared.get(product.as_str())?;
        let matches_a_pattern = list
            .iter()
            .any(|declared| table.starts_with(&format!("{declared}_")))
            || self.concepts.iter().any(|(concept, owner)| {
                owner == product && table.starts_with(&format!("{concept}_"))
            });
        matches_a_pattern.then(|| {
            format!("{table} matches a name pattern of tables owned by {product}. Declare it explicitly.")
        })
    }

    /// This product's migrations in history order.
    #[must_use]
    pub fn plan_for(&self, product: &Product) -> Vec<Migration> {
        self.migrations
            .values()
            .filter(|migration| migration.product() == product)
            .cloned()
            .collect()
    }

    /// Migrations the applied history still owes, in order, or the first conflict it found.
    ///
    /// History must match an exact prefix, even if the numeric orders are not consecutive.
    pub fn missing(&self, applied: &[Applied]) -> Result<Vec<Migration>, LedgerError> {
        let mut planned = self.migrations.values();
        for record in applied {
            let Some(migration) = planned.next().filter(|m| m.order() == record.order) else {
                return Err(if self.migrations.contains_key(&record.order) {
                    LedgerError::HistoryMismatch
                } else {
                    LedgerError::UnownedMigration
                });
            };
            if migration.checksum() != record.checksum {
                return Err(LedgerError::ChecksumMismatch);
            }
            if migration.product() != &record.product {
                return Err(LedgerError::OwnerMismatch);
            }
        }
        Ok(planned.cloned().collect())
    }

    /// The operator report: who owns what, and what the ledger refuses.
    #[must_use]
    pub fn report(&self) -> String {
        let mut out = String::new();
        out.push_str("products: ");
        out.push_str(
            self.allowed
                .iter()
                .map(Product::to_string)
                .collect::<Vec<String>>()
                .join(", ")
                .as_str(),
        );
        out.push('\n');
        for (table, owner) in &self.owners {
            out.push_str(&format!("table {table} owned by {owner}\n"));
        }
        for (order, migration) in &self.migrations {
            out.push_str(&format!(
                "migration {order} owned by {} ({})\n",
                migration.product,
                migration.id()
            ));
        }
        out
    }

    fn require_allowed(&self, product: &Product) -> Result<(), LedgerError> {
        if self.allowed.iter().any(|allowed| allowed == product) {
            return Ok(());
        }
        Err(LedgerError::ProductNotAllowed)
    }
}

fn under_concept(table: &str, concept: &str) -> bool {
    table == concept
        || table
            .strip_prefix(concept)
            .is_some_and(|suffix| suffix.starts_with('_'))
}

fn validated_name(name: &str) -> Result<String, LedgerError> {
    let bytes = name.as_bytes();
    if bytes.is_empty()
        || bytes.len() > MAX_NAME_BYTES
        || !bytes.first().is_some_and(|byte| byte.is_ascii_lowercase())
        || !bytes
            .iter()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'_')
    {
        return Err(LedgerError::InvalidName);
    }
    Ok(name.to_owned())
}
