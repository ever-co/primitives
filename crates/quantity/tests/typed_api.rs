// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_quantity::{
    MAX_UNITS, QuantityError, StockBalance, StockChange, apply_stock_change, plan_stock_changes,
};

const START: StockBalance = StockBalance {
    on_hand: 8,
    held: 2,
    protected: 1,
};

#[test]
fn existing_callers_can_apply_typed_changes_and_empty_plans() -> Result<(), QuantityError> {
    let hold = StockChange::new("hold", 3)?;
    let consume = StockChange::Consume(4);
    let next = apply_stock_change(START, hold)?;
    assert_eq!(next.held, 5);
    assert_eq!(plan_stock_changes(START, &[])?, START);
    assert_eq!(
        plan_stock_changes(START, &[hold, consume])?,
        StockBalance {
            on_hand: 4,
            held: 1,
            protected: 1
        },
    );
    Ok(())
}

#[test]
fn typed_variants_cannot_bypass_validation_or_change_error_precedence() {
    let invalid = StockBalance { held: 8, ..START };
    let zero = StockChange::Hold(0);
    assert_eq!(
        plan_stock_changes(invalid, &[]),
        Err(QuantityError::InvalidBalance)
    );
    assert_eq!(
        apply_stock_change(invalid, zero),
        Err(QuantityError::InvalidBalance)
    );
    for action in [
        zero,
        StockChange::Release(-1),
        StockChange::Consume(MAX_UNITS + 1),
    ] {
        assert_eq!(
            apply_stock_change(START, action),
            Err(QuantityError::InvalidQuantity)
        );
    }
    assert_eq!(
        plan_stock_changes(START, &[StockChange::Hold(6), zero]),
        Err(QuantityError::Unavailable),
    );
}
