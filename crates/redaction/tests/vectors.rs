// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_redaction::*;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Records {
    headers: Vec<Header>,
    bodies: Vec<Case<Value>>,
    literals: Vec<Literal>,
    preserve: Vec<String>,
    text: Vec<Text>,
    urls: Vec<Case<String>>,
    scan: Vec<Offset>,
    values: Vec<Case<String>>,
    diagnostics: Vec<Case<String>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case<T> {
    input: T,
    expected: T,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Header {
    input: Value,
    #[serde(default)]
    extra: Vec<String>,
    expected: Value,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Text {
    input: String,
    cleaned: String,
    redactions: usize,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Offset {
    input: String,
    index: usize,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Literal {
    input: String,
    secrets: Vec<String>,
    expected: String,
}

#[test]
fn shared_records() -> Result<(), Box<dyn std::error::Error>> {
    let v: Records =
        serde_json::from_str(include_str!("../../../spec/redaction/vectors/records.json"))?;
    assert_eq!(
        [
            v.headers.len(),
            v.bodies.len(),
            v.literals.len(),
            v.preserve.len(),
            v.text.len(),
            v.urls.len(),
            v.scan.len(),
            v.values.len(),
            v.diagnostics.len()
        ],
        [8, 2, 6, 6, 7, 6, 4, 4, 13]
    );
    for row in v.headers {
        let extra: Vec<_> = row.extra.iter().map(String::as_str).collect();
        assert_eq!(redact_headers(&row.input, &extra), row.expected);
    }
    for row in v.bodies {
        assert_eq!(redact_body(&row.input), row.expected);
    }
    for row in v.literals {
        let mut keys: Vec<_> = row.secrets.iter().map(String::as_str).collect();
        assert_eq!(redact_string(&row.input, &keys), row.expected);
        keys.reverse();
        assert_eq!(redact_string(&row.input, &keys), row.expected);
    }
    for row in v.preserve {
        assert_eq!(
            redact_secrets(&row),
            Redaction {
                cleaned: row.clone(),
                redactions: 0
            }
        );
        assert_eq!(redact_error_text(&row), row);
    }
    for row in v.text {
        assert_eq!(
            redact_secrets(&row.input),
            Redaction {
                cleaned: row.cleaned,
                redactions: row.redactions
            }
        );
    }
    for row in v.urls {
        assert_eq!(redact_secret_url(&row.input), row.expected);
    }
    for row in v.values {
        assert_eq!(redact_secret_value(&row.input), row.expected);
    }
    for row in v.diagnostics {
        assert_eq!(redact_error_text(&row.input), row.expected);
    }
    for row in v.scan {
        assert!(contains_secret(&row.input));
        assert_eq!(
            scan_for_secrets(&row.input),
            [SecretMatch {
                pattern: "generic",
                matched: "…",
                index: row.index
            }]
        );
    }
    Ok(())
}

#[test]
fn report_and_depth() {
    let mut body = json!({"name":"bottom"});
    for _ in 0..80 {
        body = Value::Array(vec![body]);
    }
    assert!(!redact_body(&body).to_string().contains("bottom"));
    assert_eq!(
        redact_headers(&json!({"Accept":[1]}), &[]),
        json!({"Accept":"[REDACTED]"})
    );
    let report = json!({"warnings":[null,"Basic example"],"logs":[{"message":"Basic sample","id":4}],"other":"Basic example"});
    assert_eq!(
        redact_generation_text(report),
        json!({"warnings":[null,"Basic [redacted secret]"],"logs":[{"message":"Basic [redacted secret]","id":4}],"other":"Basic example"})
    );
}

#[test]
fn distinct_spans_and_offsets() {
    let input = "😀 token-1234567890 x token-1234567890";
    let hits = scan_for_secrets(input);
    assert_eq!(
        hits.iter().map(|hit| hit.index).collect::<Vec<_>>(),
        [3, 22]
    );
    let input = "-----BEGIN EC PRIVATE KEY-----\nabc\n".repeat(256);
    assert_eq!(scan_for_secrets(&input).len(), 256);
    assert_eq!(
        redact_secrets(&input).cleaned,
        "[redacted secret]".repeat(256)
    );
}
