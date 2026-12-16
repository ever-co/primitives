// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_rules::*;
use serde_json::{Value, json};
use std::cell::Cell;

#[derive(Default)]
struct Native(Cell<usize>);
impl PatternHost for Native {
    fn matches(&self, source: &str, subject: &str) -> Option<bool> {
        self.0.set(self.0.get() + 1);
        let expression = regress::Regex::from_unicode(
            source.encode_utf16().map(u32::from),
            regress::Flags::default(),
        )
        .ok()?;
        let text: Vec<_> = subject.encode_utf16().collect();
        Some(expression.find_from_ucs2(&text, 0).next().is_some())
    }
}

#[test]
fn shared_decisions_and_negations() -> Result<(), serde_json::Error> {
    let rows: Vec<(Value, Value, bool, Option<String>)> =
        serde_json::from_str(include_str!("../../../spec/rules/vectors/comparisons.json"))?;
    let native = Native::default();
    assert_eq!(rows.len(), 324);
    for (index, (mut rule, context, matched, issue)) in rows.into_iter().enumerate() {
        for negate in [false, true] {
            rule["isNegated"] = json!(negate);
            let decision = match issue.as_deref() {
                Some("unresolved") => Decision::Unresolved,
                Some("coercion") => Decision::CoercionFailed,
                _ if matched != negate => Decision::Matched,
                _ => Decision::Mismatch,
            };
            assert_eq!(decide(&rule, &context, &native), decision, "case {index}");
            assert_eq!(
                matches_rule(&rule, &context, &native),
                decision == Decision::Matched
            );
        }
    }
    assert!(native.0.get() > 0);
    Ok(())
}

#[test]
fn grouped_traces() -> Result<(), serde_json::Error> {
    let rows: Vec<Value> =
        serde_json::from_str(include_str!("../../../spec/rules/vectors/groups.json"))?;
    let native = Native::default();
    assert_eq!(rows.len(), 6);
    for row in rows {
        let rules: Vec<Value> = serde_json::from_value(row["rules"].clone())?;
        let context = &row["context"];
        let include = row["includeInactive"] == true;
        let expected: Trace = serde_json::from_value(row["expected"].clone())?;
        assert_eq!(
            evaluate_rule_set(&rules, context, include, &native),
            expected
        );
        assert_eq!(
            rule_set_matches(&rules, context, include, &native),
            expected.matched
        );
    }
    Ok(())
}

#[test]
fn write_checks() -> Result<(), serde_json::Error> {
    let validation: Vec<(Value, Vec<String>)> =
        serde_json::from_str(include_str!("../../../spec/rules/vectors/validation.json"))?;
    assert_eq!(validation.len(), 20);
    for (rule, codes) in validation {
        assert_eq!(validate_rule_definition(&rule), codes);
    }
    let rule = json!({"ownerType":"PRICE","ownerId":"row","scope":"ITEM","attribute":"v","operator":"EQ","value":"1","valueType":"STRING"});
    for (limit, distinct) in [(20, true), (50, false)] {
        let rules: Vec<_> = (0..=limit)
            .map(|i| {
                let mut item = rule.clone();
                item["groupIndex"] = json!(if distinct { i } else { 0 });
                item
            })
            .collect();
        assert!(validate_rule_set(&rules[..limit]).is_empty());
        assert_eq!(validate_rule_set(&rules), ["RULE_SET_TOO_COMPLEX"]);
    }
    Ok(())
}

#[test]
fn scope_and_operator_matrices() -> Result<(), serde_json::Error> {
    let scopes: Vec<(String, Vec<String>)> =
        serde_json::from_str(include_str!("../../../spec/rules/vectors/scopes.json"))?;
    let operators: Vec<(String, Vec<String>)> =
        serde_json::from_str(include_str!("../../../spec/rules/vectors/operators.json"))?;
    assert_eq!(scopes.len(), 19);
    assert_eq!(operators.len(), 6);
    for (owner, allowed) in &scopes {
        for scope in scopes.iter().flat_map(|(_, v)| v) {
            assert_eq!(
                is_scope_allowed_for_owner_type(owner, scope),
                allowed.contains(scope)
            );
        }
    }
    for (kind, allowed) in &operators {
        for op in operators.iter().flat_map(|(_, v)| v) {
            assert_eq!(is_operator_allowed_for_type(op, kind), allowed.contains(op));
        }
    }
    assert!(!is_scope_allowed_for_owner_type("constructor", "ITEM"));
    assert!(!is_operator_allowed_for_type("EQ", "constructor"));
    Ok(())
}

#[test]
fn host_only_receives_approved_sources_and_bounded_subjects() {
    let host = Native::default();
    let mut rule = json!({"attribute":"v","operator":"MATCHES","value":"[","isNegated":true});
    assert_eq!(
        decide(&rule, &json!({"v":"abc"}), &host),
        Decision::CoercionFailed
    );
    rule["value"] = json!("[A-Z]{2}");
    assert_eq!(
        decide(&rule, &json!({"v":"🙂".repeat(257)}), &host),
        Decision::CoercionFailed
    );
    assert_eq!(host.0.get(), 0);
    assert!(!matches_rule(&rule, &json!({"v":"UK"}), &host));
    assert!(matches_rule(&rule, &json!({"v":"AAA"}), &host));
    rule["value"] = json!("..");
    assert!(!matches_rule(&rule, &json!({"v":"🙂"}), &host));
    assert_eq!(host.0.get(), 3);
}

#[test]
fn date_offsets_and_canonical_paths() {
    let host = Native::default();
    let rule = json!({"attribute":"v","operator":"EQ","valueType":"DATE","value":"1970-01-01"});
    for value in [
        "1970-01-01T05:45:00.000+05:45",
        "1969-12-31T24:00Z",
        "1969-12-31T19:00-05:00",
    ] {
        assert!(matches_rule(&rule, &json!({"v":value}), &host));
    }
    for value in [
        "2026-03-01T04:00:00",
        "2026-02-31",
        "2026-03-15T24:01Z",
        "03/04/2026",
        "2026-03-15T12:15:00.0000Z",
        "2000-01-01T00:00+24:00",
    ] {
        assert_eq!(
            decide(&rule, &json!({"v":value}), &host),
            Decision::CoercionFailed
        );
    }
    let ctx = json!({"rows":[{"id":"abc"}]});
    assert_eq!(
        resolve_attribute_path(&ctx, "rows.0.id").as_deref(),
        Some(&json!("abc"))
    );
    assert_eq!(
        resolve_attribute_path(&ctx, "rows.length").as_deref(),
        Some(&json!(1))
    );
    assert!(resolve_attribute_path(&ctx, "rows.00.id").is_none());
}

#[test]
fn cross_runtime_corpus() -> Result<(), Box<dyn std::error::Error>> {
    use sha2::{Digest, Sha256};
    let corpus: Value =
        serde_json::from_str(include_str!("../../../spec/rules/vectors/corpus.json"))?;
    let operators: Vec<(String, Vec<String>)> =
        serde_json::from_str(include_str!("../../../spec/rules/vectors/operators.json"))?;
    let subjects = corpus["subjects"].as_array().ok_or("subjects")?;
    let patterns = corpus["patterns"].as_array().ok_or("patterns")?;
    let host = Native::default();
    let mut tape = String::new();
    for (kind, names) in operators {
        let pool = corpus["operands"][&kind].as_array().ok_or("pool")?;
        for operator in names {
            let operands = match operator.as_str() {
                "MATCHES" => patterns.as_slice(),
                "IS_NULL" => &[Value::Null],
                _ => pool.as_slice(),
            };
            for (index, atom) in operands.iter().enumerate() {
                let value = if matches!(operator.as_str(), "IN" | "NOT_IN" | "BETWEEN") {
                    json!([atom, pool[(index + 1) % pool.len()]])
                } else {
                    atom.clone()
                };
                let rule =
                    json!({"attribute":"v","valueType":kind,"operator":operator,"value":value});
                for subject in subjects {
                    let result = decide(&rule, &json!({"v":subject}), &host);
                    tape.push(match result {
                        Decision::Matched => 'M',
                        Decision::Mismatch => 'F',
                        Decision::CoercionFailed => 'C',
                        Decision::Unresolved => 'U',
                    });
                }
            }
        }
    }
    assert_eq!(json!(tape.len()), corpus["count"]);
    assert_eq!(
        json!(
            Sha256::digest(tape)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        ),
        corpus["sha256"]
    );
    Ok(())
}
