// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_price_resolver::*;
use serde_json::{Value, json};
use std::collections::BTreeSet;

struct Fixture<'a>(&'a Value);

fn text(value: &Value) -> &str {
    value
        .as_str()
        .unwrap_or_else(|| panic!("expected a string, got {value}"))
}

impl Ports for Fixture<'_> {
    fn base(&self, row: &Value, _: BaseSource) -> Option<Base> {
        let base = &self.0["bases"][text(&row["id"])];
        (!base.is_null()).then(|| Base {
            amount: text(&base["amount"]).into(),
            currency: text(&base["currency"]).into(),
        })
    }
    fn rules(&self, row: &Value) -> Option<RuleDecision> {
        let rule = &self.0["rules"][text(&row["id"])];
        Some(RuleDecision {
            applies: rule["applies"].as_bool()?,
            matched_rules: rule["matchedRules"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|name| text(name).into())
                .collect(),
        })
    }
    fn preference(&self, attr: Preference, value: &str) -> Option<bool> {
        let key = match attr {
            Preference::Currency => "CURRENCY",
            Preference::Region => "REGION",
            Preference::Channel => "CHANNEL",
        };
        self.0["taxPreferences"]
            .as_array()?
            .iter()
            .find(|row| row["attribute"] == key && row["value"] == value)?["answer"]
            .as_bool()
    }
}

fn run(input: &Value) -> Result<Value> {
    let args = &input["args"];
    let opt = |index: usize| args[index].as_str();
    let result = match input["call"].as_str() {
        Some("windowContains") => json!(window_contains(opt(0), opt(1), text(&args[2]))?),
        Some("periodsOverlap") => json!(periods_overlap(opt(0), opt(1), opt(2), opt(3))?),
        Some("tierContains") => json!(tier_contains(text(&args[0]), opt(1), opt(2))?),
        Some("tierOverlaps") => json!(tier_overlaps(opt(0), opt(1), opt(2), opt(3))?),
        Some("minimumPriceForMargin") => json!(
            minimum_price_for_margin(text(&args[0]), text(&args[1]), text(&args[2]))?
                .amount()
                .normalized()
                .to_string()
        ),
        Some(other) => panic!("missing adapter for {other}"),
        None => return Ok(json!(resolve_price(&input["request"], &Fixture(input))?)),
    };
    Ok(json!({"result":result}))
}

fn replay(source: &str, count: usize) {
    let cases: Vec<Value> = serde_json::from_str(source).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(cases.len(), count);
    let mut ids = BTreeSet::new();
    for case in &cases {
        let id = text(&case["id"]);
        assert!(ids.insert(id), "duplicate case {id}");
        let expected = &case["expect"];
        let actual = run(&case["input"]);
        if let Some(code) = expected["throws"].as_str() {
            assert_eq!(
                actual.as_ref().err().map(|e| e.code()),
                Some(code),
                "{id}: {actual:?}"
            );
        } else {
            let value = actual.unwrap_or_else(|e| panic!("{id}: {e}"));
            let Some(fields) = expected.as_object() else {
                panic!("missing expectation for {id}")
            };
            assert!(!fields.is_empty());
            for (field, want) in fields {
                assert_eq!(value.get(field), Some(want), "{id}: {field} in {value}");
            }
        }
    }
}

macro_rules! vectors {
    ($name:ident,$size:literal) => {
        #[test]
        fn $name() {
            replay(
                include_str!(concat!(
                    "../../../spec/price-resolver/vectors/",
                    stringify!($name),
                    ".json"
                )),
                $size,
            );
        }
    };
}

vectors!(functions, 44);
vectors!(edges, 14);
vectors!(eligibility, 26);
vectors!(windows, 12);
vectors!(bands, 14);
vectors!(percent, 15);
vectors!(rounding, 15);
vectors!(chains, 8);
vectors!(bases, 12);
vectors!(precedence, 18);
vectors!(references, 12);
vectors!(tax, 18);
vectors!(margin, 11);
vectors!(validation, 22);
