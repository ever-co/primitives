// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use ever_errors::{DomainError, ErrorDetail, ErrorDetails, InvalidError};
use std::fmt;

/// Largest budget this object will hold.
///
/// The shared error format uses binary64 numbers. This limit keeps counts exact in both runtimes.
pub const MAX_BUDGET: i128 = 9_007_199_254_740_991;

/// Largest single grant, so one step cannot consume a whole migration's budget by accident.
pub const MAX_GRANT: i128 = 1_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BudgetError {
    /// Total outside `1` to [`MAX_BUDGET`].
    InvalidTotal,
    /// Grant outside `1` to [`MAX_GRANT`].
    InvalidGrant,
    /// Split into fewer than one or more than [`MAX_PARTS`] parts.
    InvalidParts,
}

impl BudgetError {
    /// Stable domain error code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidTotal => "MUTATION_BUDGET_TOTAL_INVALID",
            Self::InvalidGrant => "MUTATION_BUDGET_GRANT_INVALID",
            Self::InvalidParts => "MUTATION_BUDGET_PARTS_INVALID",
        }
    }
}

impl fmt::Display for BudgetError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::InvalidTotal => {
                "Expected a mutation budget from 1 to the exact-reportable maximum."
            }
            Self::InvalidGrant => "Expected a mutation grant from 1 to the single-step maximum.",
            Self::InvalidParts => "Expected a budget split into a supported number of parts.",
        })
    }
}

impl std::error::Error for BudgetError {}

impl TryFrom<BudgetError> for DomainError {
    type Error = InvalidError;

    fn try_from(error: BudgetError) -> Result<Self, Self::Error> {
        Self::new(error.code(), error.to_string(), ErrorDetails::new())
    }
}

/// Largest number of equal shares supported by one split.
pub const MAX_PARTS: usize = 16;

/// One granted slice of the budget.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Allocation {
    /// Index of the first row this grant covers, counting from zero.
    start: i128,
    /// How many rows it covers.
    grant: i128,
}

impl Allocation {
    /// First reserved index, counting from zero.
    #[must_use]
    pub const fn start(&self) -> i128 {
        self.start
    }

    /// Number of reserved rows.
    #[must_use]
    pub const fn grant(&self) -> i128 {
        self.grant
    }

    /// One past the last row this grant covers, so two allocations can be compared as half-open
    /// ranges.
    #[must_use]
    pub fn end(&self) -> i128 {
        self.start + self.grant
    }
}

/// Why a grant or a split was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BudgetFailure {
    /// The step asked for more rows than one step may take, or asked for no rows.
    InvalidGrant(BudgetError),
    /// The budget is smaller than what was asked for.
    Exhausted(Exhaustion),
    /// The split asked for a number of parts the ledger does not support.
    InvalidParts(BudgetError),
}

impl fmt::Display for BudgetFailure {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidGrant(error) | Self::InvalidParts(error) => write!(out, "{error}"),
            Self::Exhausted(exhaustion) => write!(out, "{exhaustion}"),
        }
    }
}

impl std::error::Error for BudgetFailure {}

impl TryFrom<BudgetFailure> for DomainError {
    type Error = InvalidError;

    fn try_from(failure: BudgetFailure) -> Result<Self, Self::Error> {
        match failure {
            BudgetFailure::InvalidGrant(error) | BudgetFailure::InvalidParts(error) => {
                error.try_into()
            }
            BudgetFailure::Exhausted(exhaustion) => exhaustion.try_into(),
        }
    }
}

/// The report a caller gets when a budget cannot cover what was asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Exhaustion {
    /// What was asked for this step.
    requested: i128,
    /// What is still free.
    remaining: i128,
    /// Total rows the budget covers.
    total: i128,
    /// Rows already granted.
    allocated: i128,
}

impl Exhaustion {
    /// Minimum rows required to serve this request.
    #[must_use]
    pub const fn requested(&self) -> i128 {
        self.requested
    }

    /// Rows available when the request was refused.
    #[must_use]
    pub const fn remaining(&self) -> i128 {
        self.remaining
    }

    /// Initial row budget.
    #[must_use]
    pub const fn total(&self) -> i128 {
        self.total
    }

    /// Rows granted before this request.
    #[must_use]
    pub const fn allocated(&self) -> i128 {
        self.allocated
    }

    /// How many rows the plan still needs.
    #[must_use]
    pub const fn shortfall(&self) -> i128 {
        self.requested - self.remaining
    }
}

impl fmt::Display for Exhaustion {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            out,
            "mutation budget exhausted: asked {} row(s), {} free of {}",
            self.requested, self.remaining, self.total
        )
    }
}

impl std::error::Error for Exhaustion {}

impl TryFrom<Exhaustion> for DomainError {
    type Error = InvalidError;

    /// Reports exhaustion through the shared envelope, with the counts a dispatcher needs to split
    /// the work instead of silently doing part of it.
    fn try_from(exhaustion: Exhaustion) -> Result<Self, Self::Error> {
        let mut details = ErrorDetails::new();
        details.insert(
            "requested".to_owned(),
            ErrorDetail::Number(exhaustion.requested as f64),
        );
        details.insert(
            "remaining".to_owned(),
            ErrorDetail::Number(exhaustion.remaining as f64),
        );
        details.insert(
            "total".to_owned(),
            ErrorDetail::Number(exhaustion.total as f64),
        );
        details.insert(
            "allocated".to_owned(),
            ErrorDetail::Number(exhaustion.allocated as f64),
        );
        details.insert(
            "shortfall".to_owned(),
            ErrorDetail::Number(exhaustion.shortfall() as f64),
        );
        Self::new("MUTATION_BUDGET_EXHAUSTED", exhaustion.to_string(), details)
    }
}

/// A fixed number of row mutations a product call may consume.
///
/// Moving the budget transfers its remaining capacity. It cannot be copied to spend it twice.
///
/// ```compile_fail
/// use ever_mutation_budget::MutationBudget;
/// let mut first = MutationBudget::new(1).unwrap();
/// let mut second = first;
/// first.allocate(1).unwrap();
/// second.allocate(1).unwrap();
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct MutationBudget {
    total: i128,
    allocated: i128,
}

impl MutationBudget {
    /// Opens a budget of `total` row mutations.
    pub fn new(total: i128) -> Result<Self, BudgetError> {
        if !(1..=MAX_BUDGET).contains(&total) {
            return Err(BudgetError::InvalidTotal);
        }
        Ok(Self {
            total,
            allocated: 0,
        })
    }

    /// Rows the budget covers in total.
    #[must_use]
    pub const fn total(&self) -> i128 {
        self.total
    }

    /// Rows already granted away.
    #[must_use]
    pub const fn allocated(&self) -> i128 {
        self.allocated
    }

    /// Rows still free.
    #[must_use]
    pub const fn remaining(&self) -> i128 {
        self.total - self.allocated
    }

    /// Grants `grant` rows, or reports [`Exhaustion`] and grants nothing.
    ///
    /// A refusal is never partial: the caller keeps its full budget and learns the shortfall, so a
    /// dispatcher can split the work instead of applying half of it.
    pub fn allocate(&mut self, grant: i128) -> Result<Allocation, BudgetFailure> {
        if grant < 1 {
            return Err(BudgetFailure::InvalidGrant(BudgetError::InvalidGrant));
        }
        if grant > MAX_GRANT {
            return Err(BudgetFailure::InvalidGrant(BudgetError::InvalidGrant));
        }
        let Some(end) = self.allocated.checked_add(grant) else {
            return Err(BudgetFailure::Exhausted(self.exhaustion_of(grant)));
        };
        if end > self.total {
            return Err(BudgetFailure::Exhausted(self.exhaustion_of(grant)));
        }
        let start = self.allocated;
        self.allocated = end;
        Ok(Allocation { start, grant })
    }

    /// Grants an equal share to each of `parts` callers, so one caller's backfill cannot starve the
    /// others of the run.
    ///
    /// Each part gets `remaining / parts` rows and the remainder is left free in the budget, which
    /// is the conservative reading: the parts never add up to more than what was free, and what is
    /// left over is still the owner's to spend. Fewer free rows than parts is [`Exhaustion`],
    /// because a part of zero rows is not a share.
    pub fn split(&mut self, parts: usize) -> Result<Vec<Allocation>, BudgetFailure> {
        if !(1..=MAX_PARTS).contains(&parts) {
            return Err(BudgetFailure::InvalidParts(BudgetError::InvalidParts));
        }
        let remaining = self.remaining();
        let parts_count = parts as i128;
        let base = remaining / parts_count;
        if base < 1 {
            return Err(BudgetFailure::Exhausted(self.exhaustion_of(parts_count)));
        }
        if base > MAX_GRANT {
            return Err(BudgetFailure::InvalidGrant(BudgetError::InvalidGrant));
        }
        let mut grants = Vec::with_capacity(parts);
        let mut start = self.allocated;
        for _ in 0..parts {
            grants.push(Allocation { start, grant: base });
            start += base;
        }
        self.allocated = start;
        Ok(grants)
    }

    /// Every grant must be valid on its own and fit together with the other grants.
    #[must_use]
    pub fn fits(&self, requests: &[i128]) -> bool {
        requests.iter().all(|rows| (1..=MAX_GRANT).contains(rows))
            && self.shortfall_for(requests) == 0
    }

    /// Rows needed beyond the free budget, saturating the sum at `i128::MAX`.
    /// A negative request cannot offset pending work. Use [`Self::fits`] to validate grants.
    #[must_use]
    pub fn shortfall_for(&self, requests: &[i128]) -> i128 {
        let mut needed: i128 = 0;
        for request in requests {
            needed = needed.saturating_add((*request).max(0));
        }
        let remaining = self.remaining();
        if needed <= remaining {
            return 0;
        }
        needed - remaining
    }

    /// Rows consumed so far, as a snapshot the dispatcher can log.
    #[must_use]
    pub const fn snapshot(&self) -> (i128, i128) {
        (self.allocated, self.remaining())
    }

    fn exhaustion_of(&self, requested: i128) -> Exhaustion {
        Exhaustion {
            requested,
            remaining: self.remaining(),
            total: self.total,
            allocated: self.allocated,
        }
    }
}
