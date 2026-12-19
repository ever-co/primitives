// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

//! The collision registry: which `(domain, member)` owns which advisory lock.

use crate::{KeySpace, LockError, LockKey, MAX_MEMBERS_PER_DOMAIN, derive_key, derive_pair_key};
use std::collections::BTreeMap;
use std::fmt;

/// Who owns a registered lock.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Registration {
    /// The product's lock namespace.
    pub domain: String,
    /// The resource inside that namespace.
    pub member: String,
}

impl fmt::Display for Registration {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{}:{}", self.domain, self.member)
    }
}

/// Two different resources that would share one advisory lock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Collision {
    /// The contended resource.
    pub key: LockKey,
    /// The registration already on file.
    pub held_by: Registration,
    /// The registration that was refused.
    pub requested: Registration,
}

impl fmt::Display for Collision {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            out,
            "{} is already held by {}, refusing {}",
            self.key.describe(),
            self.held_by,
            self.requested
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegisterError {
    /// A domain or member name was rejected.
    Name(LockError),
    /// The domain already has [`MAX_MEMBERS_PER_DOMAIN`](crate::MAX_MEMBERS_PER_DOMAIN) members.
    MemberLimit,
    /// The key belongs to a space the domain never registered.
    SpaceMismatch,
    /// Another resource already owns this key, and the error says which.
    Collision(Collision),
}

impl From<LockError> for RegisterError {
    fn from(error: LockError) -> Self {
        Self::Name(error)
    }
}

impl fmt::Display for RegisterError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name(error) => write!(out, "{error}"),
            Self::MemberLimit => out.write_str("this domain has too many registered members"),
            Self::SpaceMismatch => out.write_str("this key space is not registered for the domain"),
            Self::Collision(collision) => write!(out, "{collision}"),
        }
    }
}

impl std::error::Error for RegisterError {}

impl TryFrom<RegisterError> for ever_errors::DomainError {
    type Error = ever_errors::InvalidError;

    fn try_from(error: RegisterError) -> Result<Self, Self::Error> {
        let code = match error {
            RegisterError::Name(inner) => inner.code(),
            RegisterError::MemberLimit => "LOCK_MEMBER_LIMIT",
            RegisterError::SpaceMismatch => "LOCK_KEY_SPACE_MISMATCH",
            RegisterError::Collision(_) => "LOCK_KEY_COLLISION",
        };
        Self::new(code, error.to_string(), ever_errors::ErrorDetails::new())
    }
}

/// Every advisory lock one process knows about, keyed by `(space, key)`.
///
/// The registry is the enforcement half of the collision rule in [`LockKey`](crate::LockKey):
/// registration is total, so a second resource that hashes onto a live key is refused with the
/// two names in the error, and `owner_of` answers "who holds this number" for an operator.
#[derive(Clone, Debug, Default)]
pub struct LockRegistry {
    keys: BTreeMap<LockKey, Registration>,
    spaces: BTreeMap<String, KeySpace>,
    members: BTreeMap<String, usize>,
}

impl LockRegistry {
    /// An empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers the named member in the bigint space and returns its key.
    ///
    /// The first member of a domain fixes that domain's key space, because a product must not be
    /// able to move a lock into the other space after the database has seen it.
    pub fn register(
        &mut self,
        domain: &crate::Domain,
        member: &crate::Member,
        seed: crate::Seed,
    ) -> Result<LockKey, RegisterError> {
        let key = derive_key(domain, member, seed);
        self.register_key(key, domain.name(), member.name())?;
        Ok(key)
    }

    /// Registers the named member in the pair space and returns its key.
    pub fn register_pair(
        &mut self,
        domain: &crate::Domain,
        member: &crate::Member,
        seed: crate::Seed,
    ) -> Result<LockKey, RegisterError> {
        let key = derive_pair_key(domain, member, seed);
        self.register_key(key, domain.name(), member.name())?;
        Ok(key)
    }

    /// Registers an already derived key, such as one from
    /// [`derive_fingerprint_key`](crate::derive_fingerprint_key).
    pub fn register_key(
        &mut self,
        key: LockKey,
        domain: &str,
        member: &str,
    ) -> Result<(), RegisterError> {
        let owner = Registration {
            domain: domain.to_owned(),
            member: member.to_owned(),
        };
        if let Some(found) = self.keys.get(&key) {
            if found == &owner {
                return Ok(());
            }
            return Err(RegisterError::Collision(Collision {
                key,
                held_by: found.clone(),
                requested: owner,
            }));
        }
        if *self.members.get(domain).unwrap_or(&0) >= MAX_MEMBERS_PER_DOMAIN {
            return Err(RegisterError::MemberLimit);
        }
        match self.spaces.get(domain) {
            Some(space) if *space != key.space() => return Err(RegisterError::SpaceMismatch),
            Some(_) => {}
            None => {
                self.spaces.insert(domain.to_owned(), key.space());
            }
        }
        *self.members.entry(domain.to_owned()).or_insert(0) += 1;
        self.keys.insert(key, owner);
        Ok(())
    }

    /// The owner of a key, or `None` when nothing here claims it.
    #[must_use]
    pub fn owner_of(&self, key: LockKey) -> Option<&Registration> {
        self.keys.get(&key)
    }

    /// Every key a domain registered, in key order.
    pub fn keys_for<'a>(&'a self, domain: &'a str) -> impl Iterator<Item = LockKey> + 'a {
        self.keys
            .iter()
            .filter(move |(_, owner)| owner.domain == domain)
            .map(|(key, _)| *key)
    }

    /// The key space a domain was created in.
    #[must_use]
    pub fn space_of(&self, domain: &str) -> Option<KeySpace> {
        self.spaces.get(domain).copied()
    }

    /// Registered lock count.
    #[must_use]
    pub fn len(&self) -> usize {
        self.keys.len()
    }

    /// True when nothing is registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    /// Reports two resources that would share one key, without mutating the registry.
    ///
    /// A product that derives keys in two places (a Rust worker and a NestJS API) uses this as
    /// the start-up check that names both owners before either takes the lock.
    #[must_use]
    pub fn find_collision(&self, domain: &str, member: &str, key: LockKey) -> Option<Collision> {
        let held_by = self.keys.get(&key)?;
        let requested = Registration {
            domain: domain.to_owned(),
            member: member.to_owned(),
        };
        if held_by == &requested {
            return None;
        }
        Some(Collision {
            key,
            held_by: held_by.clone(),
            requested,
        })
    }
}
