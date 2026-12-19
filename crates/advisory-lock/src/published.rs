// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

//! The Git-owned key-space registry: which product may use which domain, and the one seed.
//!
//! L-1 in `workspace/projects/ever-primitives/research/db-guards-2026-12/LEAD-DECISIONS.md` rules
//! that a product never chooses the seed: "The seed comes from the published domain registry
//! (`spec/advisory-lock/registry.json`, owned in Git, checked by a CI tool), not from a release
//! manifest value a product supplies … key-space allocation is a review event, not a runtime
//! parameter." Split seeds across products sharing one database are the exact defect this guard
//! exists for, because two products that seed differently lock different numbers and never contend.
//!
//! The registry file is therefore the only place a seed appears, and this crate refuses a domain it
//! does not list. A product that wants a new domain sends a pull request against the file, and the
//! same rules are checked a second time by `tools/advisory-lock-registry.mjs` in CI, so a merge that
//! gives two products one domain or two overlapping pair ranges fails before any release runs.

use crate::{Domain, KeySpace, LockError, LockKey, Member, Seed, hashtext_extended, lock_name};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt;

/// The registry layout this crate reads. A file that names another version is refused rather than
/// guessed at.
pub const REGISTRY_VERSION: u64 = 1;

/// Hex characters the published seed is spelled with (`455645525f443138` is `EVER_D18`).
pub const SEED_HEX_LEN: usize = 16;

/// One product's share of the pair key space.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegisteredProduct {
    /// The product name, as the coordinated release names it.
    name: String,
    /// Lowest `key1` this product may use for a legacy `pg_advisory_lock(key1, key2)` call.
    pair_from: i32,
    /// Highest `key1` this product may use.
    pair_to: i32,
}

impl RegisteredProduct {
    /// The product name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The inclusive `key1` range allocated to this product.
    #[must_use]
    pub fn pair_range(&self) -> (i32, i32) {
        (self.pair_from, self.pair_to)
    }
}

/// One domain the registry admits, with the key space its members must live in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegisteredDomain {
    /// The registered domain name.
    name: String,
    /// Which of the two PostgreSQL key spaces this domain's locks live in.
    space: KeySpace,
    /// The `key1` a `pair` domain is allocated, `None` for a `bigint` domain.
    key1: Option<i32>,
    /// The product whose entry in the registry lists this domain.
    product: String,
}

impl RegisteredDomain {
    /// The registered name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The key space this domain was registered in.
    #[must_use]
    pub const fn space(&self) -> KeySpace {
        self.space
    }

    /// The allocated `key1` of a `pair` domain.
    #[must_use]
    pub const fn key1(&self) -> Option<i32> {
        self.key1
    }

    /// The product that owns this domain.
    #[must_use]
    pub fn product(&self) -> &str {
        &self.product
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistryError {
    /// The file names a layout version this crate does not read.
    UnsupportedVersion(u64),
    /// The seed is missing, not 16 hex digits, or zero. PostgreSQL skips its seed mixing for zero,
    /// so a zero seed is the unseeded hash and not a database-scoped key space.
    InvalidSeed,
    /// Two products listed the same product entry.
    DuplicateProduct(String),
    /// Two products registered the same domain name, which is the build failure L-1 asks for.
    DuplicateDomain {
        /// The contested domain name.
        domain: String,
        /// The product that listed it first.
        first: String,
        /// The product whose entry was refused.
        second: String,
    },
    /// A pair range is empty or outside the 32-bit range PostgreSQL takes.
    InvalidRange {
        /// The product whose range was refused.
        product: String,
    },
    /// Two products were allocated pair ranges that share a `key1`, which is the overlap L-1 asks CI
    /// to refuse.
    RangeOverlap {
        /// The product that holds the range on file.
        first: String,
        /// The product whose range was refused.
        second: String,
    },
    /// A `pair` domain names a `key1` outside its own product's range.
    KeyOutsideRange {
        /// The domain that was refused.
        domain: String,
        /// The `key1` it asked for.
        key1: i32,
        /// The product that owns the range.
        product: String,
    },
    /// The domain is not in the registry, so no product may lock it.
    UnknownDomain(String),
    /// The domain is registered in the other key space.
    WrongSpace {
        /// The domain asked about.
        domain: String,
        /// The space the registry lists for it.
        registered: KeySpace,
        /// The space the call wanted.
        asked: KeySpace,
    },
    /// A domain or member name was rejected by [`crate::Domain`] or [`crate::Member`].
    Name(LockError),
}

impl From<LockError> for RegistryError {
    fn from(error: LockError) -> Self {
        Self::Name(error)
    }
}

impl RegistryError {
    /// Stable domain error code for the shared error envelope.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnsupportedVersion(_) => "LOCK_REGISTRY_VERSION_UNSUPPORTED",
            Self::InvalidSeed => "LOCK_REGISTRY_SEED_INVALID",
            Self::DuplicateProduct(_) => "LOCK_REGISTRY_PRODUCT_DUPLICATE",
            Self::DuplicateDomain { .. } => "LOCK_REGISTRY_DOMAIN_DUPLICATE",
            Self::InvalidRange { .. } => "LOCK_REGISTRY_RANGE_INVALID",
            Self::RangeOverlap { .. } => "LOCK_REGISTRY_RANGE_OVERLAP",
            Self::KeyOutsideRange { .. } => "LOCK_REGISTRY_KEY_OUTSIDE_RANGE",
            Self::UnknownDomain(_) => "LOCK_REGISTRY_DOMAIN_UNKNOWN",
            Self::WrongSpace { .. } => "LOCK_KEY_SPACE_MISMATCH",
            Self::Name(inner) => inner.code(),
        }
    }
}

impl fmt::Display for RegistryError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedVersion(found) => {
                write!(out, "registry version {found}, this crate reads {REGISTRY_VERSION}")
            }
            Self::InvalidSeed => out.write_str(
                "the registry must publish one non-zero seed as 16 hex digits; seed 0 is the unseeded hash",
            ),
            Self::DuplicateProduct(product) => write!(out, "product {product} is listed twice"),
            Self::DuplicateDomain {
                domain,
                first,
                second,
            } => write!(
                out,
                "domain {domain} is registered to {first} and to {second}; one domain has one owner"
            ),
            Self::InvalidRange { product } => {
                write!(out, "{product} has an empty or out-of-range pair key range")
            }
            Self::RangeOverlap { first, second } => write!(
                out,
                "{second} overlaps the pair key range already allocated to {first}"
            ),
            Self::KeyOutsideRange {
                domain,
                key1,
                product,
            } => write!(
                out,
                "domain {domain} asks for key1 {key1}, outside the range allocated to {product}"
            ),
            Self::UnknownDomain(domain) => {
                write!(out, "domain {domain} is not in the published key-space registry")
            }
            Self::WrongSpace {
                domain,
                registered,
                asked,
            } => write!(
                out,
                "domain {domain} is registered in the {registered} space, not {asked}"
            ),
            Self::Name(inner) => write!(out, "{inner}"),
        }
    }
}

impl std::error::Error for RegistryError {}

impl TryFrom<RegistryError> for ever_errors::DomainError {
    type Error = ever_errors::InvalidError;

    fn try_from(error: RegistryError) -> Result<Self, Self::Error> {
        let code = error.code();
        Self::new(code, error.to_string(), ever_errors::ErrorDetails::new())
    }
}

/// Reads the published registry text with the rules of [`DomainRegistry::load`].
///
/// A convenience for release tooling that only needs the answer, such as the vector generator in
/// `crates/advisory-lock/examples/keys.rs`.
#[allow(clippy::module_name_repetitions)]
pub fn load_registry(text: &str) -> Result<DomainRegistry, RegistryError> {
    DomainRegistry::load(text)
}

/// The published allocation of domains, pair ranges and the one seed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DomainRegistry {
    seed: Seed,
    products: Vec<RegisteredProduct>,
    domains: BTreeMap<String, RegisteredDomain>,
}

impl DomainRegistry {
    /// Reads the published registry text, which is `spec/advisory-lock/registry.json`.
    ///
    /// The refusals arrive in the order a reviewer needs them: layout version, then the seed, then
    /// each product entry, then each domain against the ranges and against every earlier domain.
    pub fn load(text: &str) -> Result<Self, RegistryError> {
        let document: Value =
            serde_json::from_str(text).map_err(|_| RegistryError::UnsupportedVersion(0))?;
        let version = document
            .get("version")
            .and_then(Value::as_u64)
            .unwrap_or_default();
        if version != REGISTRY_VERSION {
            return Err(RegistryError::UnsupportedVersion(version));
        }
        let seed = document
            .get("seed")
            .and_then(Value::as_str)
            .filter(|seed| seed.len() == SEED_HEX_LEN)
            .and_then(|seed| u64::from_str_radix(seed, 16).ok())
            .filter(|seed| *seed != 0)
            .ok_or(RegistryError::InvalidSeed)?;
        let entries = document
            .get("products")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        if entries.is_empty() {
            return Err(RegistryError::DuplicateProduct(String::new()));
        }
        let mut products: Vec<RegisteredProduct> = Vec::with_capacity(entries.len());
        let mut domains: BTreeMap<String, RegisteredDomain> = BTreeMap::new();
        for entry in &entries {
            let product = entry
                .get("product")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            Domain::new(&product).map_err(RegistryError::from)?;
            if products.iter().any(|known| known.name == product) {
                return Err(RegistryError::DuplicateProduct(product));
            }
            let from = entry
                .get("pairRange")
                .and_then(|range| range.get("from"))
                .and_then(Value::as_i64)
                .unwrap_or(i64::from(i32::MIN));
            let to = entry
                .get("pairRange")
                .and_then(|range| range.get("to"))
                .and_then(Value::as_i64)
                .unwrap_or(i64::from(i32::MIN));
            if from > i64::from(i32::MAX)
                || to > i64::from(i32::MAX)
                || from > to
                || from == 0
                || to == 0
            {
                return Err(RegistryError::InvalidRange {
                    product: product.clone(),
                });
            }
            let (from, to) = (from as i32, to as i32);
            if let Some(clash) = products
                .iter()
                .find(|known| known.pair_from <= to && from <= known.pair_to)
            {
                return Err(RegistryError::RangeOverlap {
                    first: clash.name.clone(),
                    second: product.clone(),
                });
            }
            products.push(RegisteredProduct {
                name: product.clone(),
                pair_from: from,
                pair_to: to,
            });
            let listed = entry
                .get("domains")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            for domain in &listed {
                let name = domain
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                Domain::new(&name).map_err(RegistryError::from)?;
                let space = match domain.get("space").and_then(Value::as_str) {
                    Some("bigint") => KeySpace::BigInt,
                    Some("pair") => KeySpace::Pair,
                    _ => {
                        return Err(RegistryError::WrongSpace {
                            domain: name,
                            registered: KeySpace::BigInt,
                            asked: KeySpace::Pair,
                        });
                    }
                };
                let key1 = match space {
                    KeySpace::BigInt => None,
                    KeySpace::Pair => {
                        let key1 = domain
                            .get("key1")
                            .and_then(Value::as_i64)
                            .filter(|key1| {
                                *key1 != 0 && i64::from(from) <= *key1 && *key1 <= i64::from(to)
                            })
                            .ok_or(RegistryError::KeyOutsideRange {
                                domain: name.clone(),
                                key1: domain.get("key1").and_then(Value::as_i64).unwrap_or(0)
                                    as i32,
                                product: product.clone(),
                            })?;
                        Some(key1 as i32)
                    }
                };
                if let Some(previous) = domains.get(&name) {
                    return Err(RegistryError::DuplicateDomain {
                        domain: name,
                        first: previous.product.clone(),
                        second: product.clone(),
                    });
                }
                let entry = RegisteredDomain {
                    name: name.clone(),
                    space,
                    key1,
                    product: product.clone(),
                };
                domains.insert(name, entry);
            }
        }
        Ok(Self {
            seed: Seed::new(seed),
            products,
            domains,
        })
    }

    /// The one database-scoped seed. A product supplies nothing here.
    #[must_use]
    pub const fn seed(&self) -> Seed {
        self.seed
    }

    /// Every product entry, in the order the file lists them.
    #[must_use]
    pub fn products(&self) -> &[RegisteredProduct] {
        &self.products
    }

    /// Every registered domain, sorted by name.
    pub fn domains(&self) -> impl Iterator<Item = &RegisteredDomain> {
        self.domains.values()
    }

    /// The domains one product registered.
    pub fn domains_of(&self, product: &str) -> impl Iterator<Item = &RegisteredDomain> {
        self.domains
            .values()
            .filter(move |domain| domain.product == product)
    }

    /// The registry entry for one domain.
    #[must_use]
    pub fn spec_of(&self, domain: &str) -> Option<&RegisteredDomain> {
        self.domains.get(domain)
    }

    /// Which product owns this domain.
    #[must_use]
    pub fn owner_of(&self, domain: &str) -> Option<&str> {
        self.domains.get(domain).map(|entry| entry.product.as_str())
    }

    /// The bigint key for a member of a registered domain, derived with the published seed.
    ///
    /// A domain that is not in the registry is [`RegistryError::UnknownDomain`], which is the machine
    /// half of "a product never chooses the seed": a product cannot derive a key for a domain nobody
    /// allocated, and cannot pass a seed of its own.
    pub fn key_for(&self, domain: &Domain, member: &Member) -> Result<LockKey, RegistryError> {
        self.require(domain, KeySpace::BigInt)?;
        Ok(LockKey::from_big_int(hashtext_extended(
            &lock_name(domain, member),
            self.seed,
        )))
    }

    /// The legacy two-32-bit key for a member of a registered `pair` domain.
    ///
    /// L-2 in `LEAD-DECISIONS.md` allows a legacy `pg_advisory_lock(key1, key2)` caller to keep its
    /// call only when its space is mapped into the registry, "with the conversion written in the
    /// crate": `key1` is the number the registry allocated to the domain, and `key2` is the low 32
    /// bits of the same `hashtextextended` derivation the bigint space uses. One number therefore
    /// never appears in two products' spaces, because the range check at load time put `key1` inside
    /// exactly one product's allocation.
    pub fn pair_key_for(&self, domain: &Domain, member: &Member) -> Result<LockKey, RegistryError> {
        let entry = self.require(domain, KeySpace::Pair)?;
        let Some(key1) = entry.key1 else {
            return Err(RegistryError::InvalidRange {
                product: entry.product.clone(),
            });
        };
        let hashed = hashtext_extended(&lock_name(domain, member), self.seed);
        Ok(LockKey::from_pair(key1, hashed as i32))
    }

    /// The SQL that proves a derived key, which is how a reviewer checks a claim about a lock.
    pub fn sql_for(&self, domain: &Domain, member: &Member) -> Result<String, RegistryError> {
        self.require(domain, KeySpace::BigInt)?;
        Ok(format!(
            "SELECT hashtextextended('{}', {});",
            lock_name(domain, member),
            self.seed.get()
        ))
    }

    fn require(
        &self,
        domain: &Domain,
        asked: KeySpace,
    ) -> Result<&RegisteredDomain, RegistryError> {
        let entry = self
            .domains
            .get(domain.name())
            .ok_or_else(|| RegistryError::UnknownDomain(domain.name().to_owned()))?;
        if entry.space != asked {
            return Err(RegistryError::WrongSpace {
                domain: domain.name().to_owned(),
                registered: entry.space,
                asked,
            });
        }
        Ok(entry)
    }
}
