// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_regex_safety::*;

#[test]
fn shared_javascript_decisions() -> Result<(), serde_json::Error> {
    let rows: Vec<(String, bool, Option<String>)> = serde_json::from_str(include_str!(
        "../../../spec/regex-safety/vectors/patterns.json"
    ))?;
    assert_eq!(rows.len(), 2663);
    let mut accepted = 0;
    for (index, (pattern, insensitive, expected)) in rows.into_iter().enumerate() {
        let result = sanitize_reg_exp(&pattern, insensitive);
        assert_eq!(
            result.as_ref().err().map(|reason| reason.code()),
            expected.as_deref(),
            "row {}",
            index + 1
        );
        if let Ok(source) = result {
            assert_eq!(source, format!("^(?:{pattern})$"));
            accepted += 1;
        }
    }
    assert_eq!(accepted, 830);
    Ok(())
}

#[test]
fn counts_utf16_before_parsing_or_matching() {
    assert!(subject_within_limit(&"🙂".repeat(256)));
    assert!(!subject_within_limit(&"🙂".repeat(257)));
    assert!(is_safe_pattern(&"🙂".repeat(128), true));
    assert_eq!(
        describe_pattern(&"🙂".repeat(129), true),
        Err(Reject::TooLong)
    );
    assert_eq!(analyze_pattern("abc", 2, true), Err(Reject::TooLong));
    assert_eq!(
        analyze_pattern(&"x".repeat(257), usize::MAX, true),
        Err(Reject::TooLong)
    );
    assert_eq!(describe_pattern("", true), Err(Reject::Empty));
}

#[test]
fn rejects_deep_inputs_at_the_length_boundary() {
    let balanced = "(".repeat(128) + &")".repeat(128);
    assert_eq!(describe_pattern(&balanced, false), Err(Reject::TooComplex));
    assert_eq!(
        describe_pattern(&"(".repeat(256), false),
        Err(Reject::Syntax)
    );
}

#[test]
fn nesting_check_ignores_literal_delimiters() {
    assert!(is_safe_pattern(&r"[()]".repeat(25), false));
    assert!(is_safe_pattern(&r"\(".repeat(60), false));
    let within = "(".repeat(10) + "x" + &")".repeat(10);
    assert!(is_safe_pattern(&within, false));
    assert_eq!(
        describe_pattern(&format!("({within})"), false),
        Err(Reject::TooComplex)
    );
}

#[test]
fn accepts_slashes_and_newlines_as_constructor_text() {
    assert!(is_safe_pattern("a/b\nc", false));
    assert_eq!(sanitize_reg_exp("a|b", false).as_deref(), Ok("^(?:a|b)$"));
}
