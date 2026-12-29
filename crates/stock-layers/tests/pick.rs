// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_stock_layers::{StockLayerError, StockLayerPlan, pick_stock_layers};
use serde::Deserialize;

#[derive(Deserialize)]
struct Case {
    name: String,
    requested: String,
    available: Vec<String>,
    #[serde(flatten)]
    expected: StockLayerPlan,
}

#[derive(Deserialize)]
struct Vectors {
    cases: Vec<Case>,
    invalid: Vec<String>,
}

#[test]
fn shared_examples() -> Result<(), Box<dyn std::error::Error>> {
    let v: Vectors =
        serde_json::from_str(include_str!("../../../spec/stock-layers/vectors/pick.json"))?;
    assert_eq!(v.cases.len(), 14);
    assert_eq!(v.invalid.len(), 20);
    for case in v.cases {
        let plan = pick_stock_layers(&case.requested, &case.available)?;
        assert_eq!(plan, case.expected, "{}", case.name);
    }
    for bad in v.invalid {
        assert_eq!(pick_stock_layers(&bad, &[]), Err(StockLayerError));
        assert_eq!(
            pick_stock_layers("1", &["1".into(), bad]),
            Err(StockLayerError)
        );
    }
    assert_eq!(StockLayerError.code(), "STOCK_LAYERS_INVALID_INPUT");
    Ok(())
}

#[test]
fn many_equal_layers_preserve_the_final_millionth() -> Result<(), StockLayerError> {
    let layers = vec!["2000000".to_owned(); 5000];
    let plan = pick_stock_layers("9007199254.740993", &layers)?;
    assert_eq!(plan.picks.len(), 4504);
    assert_eq!(plan.picks[..4503], layers[..4503]);
    assert_eq!(plan.picks[4503], "1199254.740993");
    assert_eq!(plan.uncovered, "0");
    Ok(())
}
