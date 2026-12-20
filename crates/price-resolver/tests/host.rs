// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_price_resolver::*;
use serde_json::{Value, json};
use std::cell::RefCell;

struct Preferences(RefCell<Vec<(Preference, String)>>);
impl Ports for Preferences {
    fn preference(&self, attr: Preference, value: &str) -> Option<bool> {
        self.0.borrow_mut().push((attr, value.to_owned()));
        match attr {
            Preference::Currency => None,
            Preference::Region => Some(false),
            Preference::Channel => Some(true),
        }
    }
    fn rules(&self, row: &Value) -> Option<RuleDecision> {
        Some(RuleDecision {
            applies: row["id"] != "blocked",
            matched_rules: vec!["contract".into()],
        })
    }
}

fn request(rows: Value) -> Value {
    json!({"currency":" usd ","at":"2026-07-31T23:59:59.000000001-01:00",
        "channelCode":"WEB","regionId":"west","lists":[],"candidates":rows})
}

#[test]
fn explicit_false_stops_fallback_and_invalid_rows_do_not_reach_pricing() {
    let input = request(json!([
        {"id":"blocked","currency":"USD","amount":"no price"},
        {"id":"missing","currency":"USD"},
        {"id":"sale","currency":"USD","amount":"10","priceListId":"absent"},
        {"id":"base","currency":"USD","amount":"20"}
    ]));
    let host = Preferences(RefCell::new(Vec::new()));
    let Ok(Resolution::Resolved(price)) = resolve_price(&input, &host) else {
        panic!("missing price")
    };
    assert!(!price.tax_inclusive);
    assert_eq!(
        *host.0.borrow(),
        [
            (Preference::Currency, "USD".into()),
            (Preference::Region, "west".into())
        ]
    );
    assert_eq!(
        price.matched_rules,
        [
            "contract",
            "tax-exclusive",
            "context:USD@2026-08-01T00:59:59.000000001Z"
        ]
    );
    assert_eq!(
        price.eliminated.iter().map(|r| r.code).collect::<Vec<_>>(),
        [
            "PRICE_RULES_REFUSED",
            "PRICE_LIST_NOT_LOADED",
            "PRICE_BASE_UNRESOLVED"
        ]
    );
}

#[test]
fn english_collation_has_a_stable_binary_tie_break() {
    for (first, second) in [("a", "A"), ("a\u{301}", "á"), ("é", "z"), ("10", "2")] {
        for pair in [[first, second], [second, first]] {
            let input = request(json!(
                pair.map(|id| json!({"id":id,"currency":"USD","amount":"9.99"}))
            ));
            let Ok(Resolution::Resolved(price)) = resolve_price(&input, &()) else {
                panic!("missing winner")
            };
            assert_eq!(price.price_id, first);
        }
    }
}

#[test]
fn invalid_local_dates_offsets_and_subseconds_are_errors() {
    for at in [
        "2026-02-29T12:00Z",
        "2026-01-01T00:00+00:60",
        "2026-01-01T24:00Z",
        "2026-01-01T00:00:00.1234567890Z",
        "2026-01-01T00:00:00",
        "2026-01-01T00:00:00.éZ",
    ] {
        assert_eq!(
            window_contains(None, None, at).err().map(|e| e.code()),
            Some("PRICE_INVALID_DATE")
        );
    }
}

#[test]
fn sale_tie_preserves_the_list_and_explicit_row_tax() {
    let mut input = request(json!([
        {"id":"base","currency":"USD","amount":"10"},
        {"id":"offer","priceListId":"sale","currency":"USD","amount":"10.000000","taxInclusive":false}
    ]));
    input["lists"] = json!([{"id":"sale","type":"SALE","taxInclusive":true}]);
    let host = Preferences(RefCell::new(Vec::new()));
    let Ok(Resolution::Resolved(price)) = resolve_price(&input, &host) else {
        panic!("missing price")
    };
    assert_eq!(price.price_id, "offer");
    assert_eq!(price.original_amount, None);
    assert!(!price.tax_inclusive);
    assert!(host.0.borrow().is_empty());
}
