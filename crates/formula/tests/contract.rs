// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_formula::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

#[test]
fn syntax_and_offsets() -> Result<(), serde_json::Error> {
    let examples: Value =
        serde_json::from_str(include_str!("../../../spec/formula/vectors/examples.json"))?;
    let mut corpus = Vec::new();
    for row in examples["cases"].as_array().into_iter().flatten() {
        let src = row["source"].as_str().unwrap_or_default();
        let tokens = match tokenize(src) {
            Ok(list) => json!(list),
            Err(fault) => json!(fault),
        };
        let ast = match parse(src) {
            Ok(tree) => tree.to_json(),
            Err(fault) => json!(fault),
        };
        corpus.push([tokens, ast]);
    }
    assert_eq!(corpus.len(), 399);
    // The wire digest sorts object keys even when another crate enables preserve_order.
    for value in corpus.iter_mut().flatten() {
        value.sort_all_objects();
    }
    let hash = Sha256::digest(serde_json::to_vec(&corpus)?);
    let hex: String = hash.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(Value::String(hex), examples["syntaxSha256"]);
    Ok(())
}

#[test]
fn lengths_and_error_offsets() {
    let source = format!("{}1", "1+".repeat(999));
    assert!(parse(&source).is_ok());
    assert!(matches!(
        parse(&"😀".repeat(1001)),
        Err(Fault {
            code: "FORMULA_TOO_LONG",
            position: Span {
                start: 2000,
                end: 2002
            }
        })
    ));
    assert!(matches!(
        parse("\"😀\" $"),
        Err(Fault {
            code: "UNEXPECTED_CHARACTER",
            position: Span { start: 5, end: 6 }
        })
    ));
    assert!(matches!(
        parse("\"😀\\🍎\""),
        Err(Fault {
            code: "INVALID_ESCAPE",
            position: Span { start: 3, end: 5 }
        })
    ));
    assert!(parse(&format!("{}1{}", "(".repeat(32), ")".repeat(32))).is_ok());
    assert!(matches!(
        parse(&format!("{}1{}", "(".repeat(33), ")".repeat(33))),
        Err(Fault {
            code: "FORMULA_TOO_DEEP",
            ..
        })
    ));
}

#[test]
fn compilation_examples() -> Result<(), Box<dyn std::error::Error>> {
    let examples: Value =
        serde_json::from_str(include_str!("../../../spec/formula/vectors/examples.json"))?;
    let schema = Type::from_schema(&examples["schema"]).ok_or("schema")?;
    let mut invalid = 0;
    for row in examples["cases"].as_array().into_iter().flatten() {
        let src = row["source"].as_str().ok_or("source")?;
        let expected = &row["expected"];
        match compile(src, &schema) {
            Ok(checked) => {
                assert_eq!(
                    json!(checked.result_type().kind()),
                    expected["kind"],
                    "{src}"
                );
                assert_eq!(json!(checked.references()), expected["references"], "{src}");
            }
            Err(problems) => {
                invalid += 1;
                let errors: Vec<_> = problems
                    .into_iter()
                    .map(|d| {
                        let mut tuple = vec![
                            json!(d.code),
                            json!(d.position.start),
                            json!(d.position.end),
                        ];
                        if let Some(path) = d.path {
                            tuple.push(json!(path));
                        }
                        tuple
                    })
                    .collect();
                assert_eq!(json!(errors), expected["compile"], "{src}");
            }
        }
    }
    assert_eq!(invalid, 142);
    Ok(())
}

#[test]
fn evaluation_examples() -> Result<(), Box<dyn std::error::Error>> {
    let examples: Value =
        serde_json::from_str(include_str!("../../../spec/formula/vectors/examples.json"))?;
    let schema = Type::from_schema(&examples["schema"]).ok_or("schema")?;
    let mut passed = 0;
    let mut faults = 0;
    for row in examples["cases"].as_array().into_iter().flatten() {
        if row["expected"].get("compile").is_some() {
            continue;
        }
        let src = row["source"].as_str().ok_or("source")?;
        let checked = compile(src, &schema).map_err(|_| format!("compile {src}"))?;
        match checked.evaluate(
            &examples["values"],
            examples["today"].as_str(),
            &mut Budget::default(),
        ) {
            Ok(v) => {
                let expected = row["expected"]
                    .get("value")
                    .ok_or_else(|| format!("unexpected success {src}"))?;
                assert_eq!(&v.to_plain()?, expected, "{src}");
                passed += 1;
            }
            Err(d) => {
                let mut tuple = vec![
                    json!(d.code),
                    json!(d.position.start),
                    json!(d.position.end),
                ];
                if let Some(path) = d.path {
                    tuple.push(json!(path));
                }
                assert_eq!(json!([tuple]), row["expected"]["evaluate"], "{src}");
                faults += 1;
            }
        }
    }
    assert_eq!((passed, faults), (239, 18));
    Ok(())
}
