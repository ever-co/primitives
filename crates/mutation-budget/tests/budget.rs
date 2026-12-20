// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

//! Compare grants with independent sums and verify refusal details and accounting.

use ever_errors::{DomainError, ErrorDetail, is_valid_code};
use ever_mutation_budget::{BudgetError, BudgetFailure, MAX_BUDGET, MAX_GRANT, MutationBudget};

type Failure = Box<dyn std::error::Error>;

/// An independent ledger of the same accounting: cumulative sums over `i64`, written from the
/// arithmetic the requirement states. A grant fits while the running total stays inside the budget.
fn oracle(total: i64, requests: &[i64]) -> Vec<Option<(i64, i64)>> {
    let mut used: i64 = 0;
    requests
        .iter()
        .map(|grant| {
            if *grant < 1 || used + *grant > total {
                None
            } else {
                let start = used;
                used += grant;
                Some((start, *grant))
            }
        })
        .collect()
}

#[test]
fn grants_match_the_independent_sum() -> Result<(), Failure> {
    let requests = [10_i64, 25, 1, 40, 24];
    let total: i64 = requests.iter().sum();
    let want = oracle(total, &requests);
    let mut budget = MutationBudget::new(i128::from(total))?;
    for (request, want) in requests.iter().zip(&want) {
        let got = budget.allocate(i128::from(*request))?;
        let (start, grant) = want.unwrap_or_else(|| panic!("the oracle must fit its own total"));
        assert_eq!(
            (got.start(), got.grant()),
            (i128::from(start), i128::from(grant))
        );
        assert_eq!(got.end(), i128::from(start + grant));
    }
    assert_eq!(budget.remaining(), 0);
    assert_eq!(budget.allocated(), i128::from(total));
    Ok(())
}

#[test]
fn a_refused_step_changes_nothing() -> Result<(), Failure> {
    let mut budget = MutationBudget::new(100)?;
    budget.allocate(60)?;
    let before = budget.snapshot();
    assert_eq!(before, (60, 40));
    let failure = budget.allocate(45).err();
    match failure {
        Some(BudgetFailure::Exhausted(exhaustion)) => {
            assert_eq!(exhaustion.requested(), 45);
            assert_eq!(exhaustion.remaining(), 40);
            assert_eq!(exhaustion.total(), 100);
            assert_eq!(exhaustion.allocated(), 60);
            assert_eq!(exhaustion.shortfall(), 5);
        }
        other => panic!("a step that does not fit must report exhaustion, got {other:?}"),
    }
    assert_eq!(
        budget.snapshot(),
        before,
        "a refused step must consume nothing"
    );
    // The same budget still covers a step that does fit.
    assert_eq!(budget.allocate(40)?.grant(), 40);
    assert_eq!(budget.remaining(), 0);
    Ok(())
}

#[test]
fn a_plan_is_measured_before_any_row_is_written() -> Result<(), Failure> {
    let budget = MutationBudget::new(1_000)?;
    assert!(budget.fits(&[400, 400, 200]));
    assert_eq!(budget.shortfall_for(&[400, 400, 201]), 1);
    assert_eq!(budget.shortfall_for(&[10_000, 10_000]), 19_000);
    assert_eq!(budget.shortfall_for(&[10_000]), 9_000);
    Ok(())
}

#[test]
fn a_split_gives_each_caller_an_equal_share_and_keeps_the_remainder() -> Result<(), Failure> {
    let mut budget = MutationBudget::new(100)?;
    let shares = budget.split(3)?;
    assert_eq!(shares.len(), 3);
    assert_eq!(
        shares
            .iter()
            .map(|share| share.grant())
            .collect::<Vec<i128>>(),
        vec![33, 33, 33],
        "100 split three ways is 33 each"
    );
    assert_eq!(shares[0].start(), 0);
    assert_eq!(shares[1].start(), 33);
    assert_eq!(shares[2].start(), 66);
    assert_eq!(shares[2].end(), 99);
    assert_eq!(budget.remaining(), 1, "the remainder stays free");

    // Exact division leaves nothing over.
    let mut exact = MutationBudget::new(90)?;
    let shares = exact.split(3)?;
    assert_eq!(shares.iter().map(|share| share.grant()).sum::<i128>(), 90);
    assert_eq!(exact.remaining(), 0);
    Ok(())
}

#[test]
fn plans_must_be_executable_as_individual_grants() -> Result<(), Failure> {
    let budget = MutationBudget::new(MAX_GRANT + 1)?;
    assert!(!budget.fits(&[0]));
    assert!(!budget.fits(&[MAX_GRANT + 1]));
    assert!(!budget.fits(&[MAX_GRANT, 2, -1]));
    assert_eq!(budget.shortfall_for(&[MAX_GRANT, 2, -1]), 1);
    assert_eq!(
        budget.shortfall_for(&[i128::MAX, 1]),
        i128::MAX - budget.remaining()
    );
    assert!(budget.fits(&[MAX_GRANT, 1]));
    assert!(budget.fits(&[]));
    assert_eq!(budget.snapshot(), (0, MAX_GRANT + 1));
    Ok(())
}

#[test]
fn a_split_after_consumption_reports_the_minimum_required_for_all_parts() -> Result<(), Failure> {
    for parts in 1..=16 {
        for left in 0..parts {
            let mut budget = MutationBudget::new(20)?;
            budget.allocate(20 - left)?;
            let Err(BudgetFailure::Exhausted(error)) = budget.split(parts as usize) else {
                panic!("each part needs at least one row");
            };
            assert_eq!(error.shortfall(), parts - left);
            assert_eq!(error.requested(), parts);
            assert_eq!(error.remaining(), left);
            assert_eq!(budget.snapshot(), (20 - left, left));
        }
    }
    Ok(())
}

#[test]
fn a_split_that_cannot_give_every_caller_a_row_is_refused() -> Result<(), Failure> {
    let mut budget = MutationBudget::new(2)?;
    let failure = budget.split(3).err();
    match failure {
        Some(BudgetFailure::Exhausted(exhaustion)) => {
            assert_eq!(exhaustion.total(), 2);
            assert_eq!(exhaustion.remaining(), 2);
            assert_eq!(exhaustion.shortfall(), 1);
            assert_eq!(exhaustion.requested(), 3);
        }
        other => panic!("two rows cannot serve three callers, got {other:?}"),
    }
    assert_eq!(budget.remaining(), 2, "a refused split consumes nothing");
    assert_eq!(
        budget.split(0).err(),
        Some(BudgetFailure::InvalidParts(BudgetError::InvalidParts))
    );
    Ok(())
}

#[test]
fn a_step_larger_than_one_step_may_take_is_a_programming_error() -> Result<(), Failure> {
    let mut budget = MutationBudget::new(MAX_BUDGET)?;
    assert_eq!(
        budget.allocate(MAX_GRANT + 1).err(),
        Some(BudgetFailure::InvalidGrant(BudgetError::InvalidGrant)),
        "a step above the single-step cap is not a shortfall"
    );
    assert_eq!(
        budget.allocate(0).err(),
        Some(BudgetFailure::InvalidGrant(BudgetError::InvalidGrant))
    );
    assert_eq!(budget.remaining(), MAX_BUDGET);
    Ok(())
}

#[test]
fn totals_stay_inside_the_exact_reportable_bound() -> Result<(), Failure> {
    assert_eq!(MAX_BUDGET, 9_007_199_254_740_991);
    assert_eq!(MAX_GRANT, 1_000_000);
    assert_eq!(
        MutationBudget::new(MAX_BUDGET + 1).err(),
        Some(BudgetError::InvalidTotal)
    );
    assert_eq!(
        MutationBudget::new(0).err(),
        Some(BudgetError::InvalidTotal)
    );
    assert_eq!(
        MutationBudget::new(-1).err(),
        Some(BudgetError::InvalidTotal)
    );
    Ok(())
}

#[test]
fn exhaustion_reports_the_row_counts_the_harness_records() -> Result<(), Failure> {
    let mut budget = MutationBudget::new(50)?;
    budget.allocate(40)?;
    let failure = budget
        .allocate(20)
        .err()
        .unwrap_or_else(|| panic!("expected exhaustion"));
    let error = DomainError::try_from(failure)?;
    assert!(is_valid_code(error.code()));
    assert_eq!(error.code(), "MUTATION_BUDGET_EXHAUSTED");
    let details = error.details();
    for name in ["requested", "remaining", "total", "allocated", "shortfall"] {
        let value = details
            .get(name)
            .unwrap_or_else(|| panic!("{name} must be reported"));
        match value {
            ErrorDetail::Number(number) => assert!(number.is_finite(), "{name} must be finite"),
            other => panic!("{name} must be a number, got {other:?}"),
        }
    }
    assert_eq!(details.get("remaining"), Some(&ErrorDetail::Number(10.0)));
    assert_eq!(details.get("shortfall"), Some(&ErrorDetail::Number(10.0)));
    Ok(())
}
