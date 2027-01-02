// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_stock_holds::{
    ReservedStockError, StockHoldDecision, StockHoldError, StockHoldLevel, StockHoldStage,
    adjust_reserved_stock, check_stock_hold,
};
use serde::Deserialize;

const STAGES: [StockHoldStage; 3] = [
    StockHoldStage::Preview,
    StockHoldStage::Locked,
    StockHoldStage::LockedAllowNegative,
];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Case {
    name: String,
    level: Option<StockHoldLevel>,
    requested: String,
    require_stock: bool,
    result: [StockHoldDecision; 3],
}

#[derive(Deserialize)]
struct Invalid {
    level: Option<StockHoldLevel>,
    requested: String,
}

#[derive(Deserialize)]
struct Examples {
    cases: Vec<Case>,
    invalid: Vec<Invalid>,
}

#[test]
fn shared_examples() -> Result<(), Box<dyn std::error::Error>> {
    let examples: Examples =
        serde_json::from_str(include_str!("../../../spec/stock-holds/vectors/holds.json"))?;
    for case in examples.cases {
        for (stage, expected) in STAGES.into_iter().zip(case.result) {
            assert_eq!(
                check_stock_hold(
                    case.level.as_ref(),
                    &case.requested,
                    stage,
                    case.require_stock
                ),
                Ok(expected),
                "{} {stage:?}",
                case.name
            );
        }
    }
    for case in examples.invalid {
        for stage in STAGES {
            assert_eq!(
                check_stock_hold(case.level.as_ref(), &case.requested, stage, false),
                Err(StockHoldError)
            );
        }
    }
    assert_eq!(StockHoldError.code(), "STOCK_HOLD_INVALID_INPUT");
    Ok(())
}

#[test]
fn missing_limit_is_not_uncapped() {
    let level = serde_json::json!({
        "onHand":"0","reserved":"0","safetyStock":"0","isUnlimited":false,"allowBackorder":true
    });
    assert!(serde_json::from_value::<StockHoldLevel>(level).is_err());
}

#[test]
fn recheck_the_new_balance() {
    let mut level = StockHoldLevel {
        on_hand: "10".into(),
        reserved: "6".into(),
        safety_stock: "1".into(),
        is_unlimited: false,
        allow_backorder: true,
        backorder_limit: Some("2".into()),
    };
    assert_eq!(
        check_stock_hold(Some(&level), "5", StockHoldStage::Preview, false),
        Ok(StockHoldDecision::Permitted)
    );
    level.reserved = "8".into();
    assert_eq!(
        check_stock_hold(Some(&level), "5", StockHoldStage::Locked, false),
        Ok(StockHoldDecision::BackorderLimitExceeded)
    );
    level.allow_backorder = false;
    assert_eq!(
        check_stock_hold(Some(&level), "5", StockHoldStage::Locked, false),
        Ok(StockHoldDecision::InsufficientAvailable)
    );
}

#[derive(Deserialize)]
struct Adjustments {
    valid: Vec<(String, String, String)>,
    refused: Vec<(String, String, String)>,
}

#[test]
fn exact_reserved_balances() -> Result<(), serde_json::Error> {
    let adjustments: Adjustments = serde_json::from_str(include_str!(
        "../../../spec/stock-holds/vectors/adjustments.json"
    ))?;
    for (reserved, delta, expected) in adjustments.valid {
        assert_eq!(
            adjust_reserved_stock(&reserved, &delta),
            Ok(expected),
            "{reserved} + {delta}"
        );
    }
    for (reserved, delta, code) in adjustments.refused {
        assert_eq!(
            adjust_reserved_stock(&reserved, &delta).map_err(|e| e.code()),
            Err(code.as_str()),
            "{reserved} + {delta}"
        );
    }
    Ok(())
}

#[test]
fn permission_is_separate_from_capacity() {
    let level = StockHoldLevel {
        on_hand: "0".into(),
        reserved: "99999999999999.999999".into(),
        safety_stock: "0".into(),
        is_unlimited: true,
        allow_backorder: false,
        backorder_limit: None,
    };
    assert_eq!(
        check_stock_hold(Some(&level), "0.000001", StockHoldStage::Locked, false),
        Ok(StockHoldDecision::Permitted)
    );
    assert_eq!(
        adjust_reserved_stock(&level.reserved, "0.000001"),
        Err(ReservedStockError::Overflow)
    );
}
