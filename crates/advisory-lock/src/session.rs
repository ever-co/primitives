// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

//! Session-level and transaction-level advisory lock bookkeeping for one database session.
//!
//! Every rule here is PostgreSQL 19 §13.3.5 and §9.29.10:
//! - "Once acquired at session level, an advisory lock is held until explicitly released or the
//!   session ends", and a session-level lock "will still be held following the rollback";
//! - transaction-level requests "are automatically released at the end of the transaction, and
//!   there is no explicit unlock operation";
//! - "Multiple session-level lock requests stack, so that if the same resource identifier is
//!   locked three times there must then be three unlock requests";
//! - "If a session already holds a given advisory lock, additional requests by it will always
//!   succeed, even if other sessions are awaiting the lock";
//! - `pg_advisory_unlock` "Returns true if the lock is successfully released. If the lock was not
//!   held, false is returned, and in addition, an SQL warning will be reported by the server."
//!
//! The adapter supplies the answer PostgreSQL gave; this module keeps the depth honest so a
//! release path that forgot a matching acquire cannot pretend the lock is free.

use crate::LockKey;
use std::collections::BTreeMap;
use std::fmt;

/// Whether the lock follows the session or the transaction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LockScope {
    /// Held until released or the session ends; survives a rollback.
    Session,
    /// Released at transaction end; cannot be released by hand.
    Transaction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AcquireOutcome {
    /// The lock is now held by this session; `depth` counts the stacked requests.
    Granted {
        /// How many requests for this resource this session now has outstanding.
        depth: u32,
        /// True when PostgreSQL was not asked, because this session already held the lock.
        reentrant: bool,
    },
    /// `pg_try_advisory_lock` returned false: another session holds it.
    Busy,
    /// A transaction-level lock was "released" by hand, which PostgreSQL does not offer.
    NoManualRelease,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReleaseOutcome {
    /// One stacked request was released; `depth` is what remains.
    Released {
        /// Outstanding requests for this resource still held by this session.
        depth: u32,
    },
    /// The session did not hold the lock. `pg_advisory_unlock` returns false and warns.
    NotHeld,
    /// A transaction-level lock was "released" by hand, which PostgreSQL does not offer.
    NoManualRelease,
}

impl fmt::Display for ReleaseOutcome {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::Released { depth } => {
                return write!(out, "released, {depth} request(s) still held");
            }
            Self::NotHeld => "the session does not hold this advisory lock",
            Self::NoManualRelease => "transaction-level advisory locks have no manual release",
        })
    }
}

/// The advisory locks one database session believes it holds.
#[derive(Clone, Debug, Default)]
pub struct SessionLocks {
    session: BTreeMap<LockKey, u32>,
    transaction: BTreeMap<LockKey, u32>,
}

impl SessionLocks {
    /// A session with nothing held.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Records the result of one acquire request.
    ///
    /// `available` is what `pg_try_advisory_lock` answered. When this session already holds the
    /// resource PostgreSQL grants the request regardless of other waiters, so the depth increases
    /// and `available` is not consulted; passing `false` in that case still grants.
    #[must_use]
    pub fn acquire(&mut self, key: LockKey, scope: LockScope, available: bool) -> AcquireOutcome {
        let held = self.depth(key, scope);
        if held > 0 {
            self.bump(key, scope);
            return AcquireOutcome::Granted {
                depth: held + 1,
                reentrant: true,
            };
        }
        if !available {
            return AcquireOutcome::Busy;
        }
        self.bump(key, scope);
        AcquireOutcome::Granted {
            depth: 1,
            reentrant: false,
        }
    }

    /// Records one `pg_advisory_unlock` for a session-level lock.
    #[must_use]
    pub fn release(&mut self, key: LockKey, scope: LockScope) -> ReleaseOutcome {
        if scope == LockScope::Transaction {
            return ReleaseOutcome::NoManualRelease;
        }
        let Some(current) = self.session.get(&key).copied() else {
            return ReleaseOutcome::NotHeld;
        };
        if current == 1 {
            self.session.remove(&key);
            return ReleaseOutcome::Released { depth: 0 };
        }
        self.session.insert(key, current - 1);
        ReleaseOutcome::Released { depth: current - 1 }
    }

    /// Transaction end: transaction-level locks are gone, session-level locks stay held.
    /// Returns how many transaction-level resources were released.
    pub fn end_transaction(&mut self) -> usize {
        let released = self.transaction.len();
        self.transaction.clear();
        released
    }

    /// Aborted transaction: the same, because a rollback releases transaction-level locks and
    /// leaves session-level locks alone.
    pub fn abort_transaction(&mut self) -> usize {
        self.end_transaction()
    }

    /// `pg_advisory_unlock_all`, which PostgreSQL also runs implicitly at session end.
    /// Returns how many session-level resources were released.
    pub fn release_all(&mut self) -> usize {
        let released = self.session.len();
        self.session.clear();
        released
    }

    /// Outstanding requests for one resource in one scope.
    #[must_use]
    pub fn depth(&self, key: LockKey, scope: LockScope) -> u32 {
        match scope {
            LockScope::Session => self.session.get(&key).copied().unwrap_or_default(),
            LockScope::Transaction => self.transaction.get(&key).copied().unwrap_or_default(),
        }
    }

    /// True when this session holds the resource in either scope.
    #[must_use]
    pub fn holds(&self, key: LockKey) -> bool {
        self.depth(key, LockScope::Session) > 0 || self.depth(key, LockScope::Transaction) > 0
    }

    /// Resources still held at session end, for the evidence a release operator keeps.
    pub fn outstanding(&self) -> impl Iterator<Item = (LockKey, LockScope, u32)> + '_ {
        let session = self
            .session
            .iter()
            .map(|(key, depth)| (*key, LockScope::Session, *depth));
        let transaction = self
            .transaction
            .iter()
            .map(|(key, depth)| (*key, LockScope::Transaction, *depth));
        session.chain(transaction)
    }

    fn bump(&mut self, key: LockKey, scope: LockScope) {
        let table = match scope {
            LockScope::Session => &mut self.session,
            LockScope::Transaction => &mut self.transaction,
        };
        *table.entry(key).or_insert(0) += 1;
    }
}
