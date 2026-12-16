// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

mod diagnostics;
mod patterns;
mod records;
mod url;

pub use diagnostics::{redact_error_text, redact_generation_text};
pub use patterns::{Redaction, SecretMatch, contains_secret, redact_secrets, scan_for_secrets};
pub use records::{
    REDACTED_BODY_FIELDS, REDACTED_HEADERS, redact_body, redact_headers, redact_string,
};
pub use url::{REDACTED_MARKER, redact_secret_url, redact_secret_value};

// Match the source runtime's word boundaries and whitespace, including BOM but not NEL.
// All patterns are fixed at build time. Matching never compiles caller input.
fn compile(pattern: &'static str) -> regex::Regex {
    let source=pattern.replace(r"\b",r"(?-u:\b)").replace(r"\s",r"[\x09-\x0d\x20\u{a0}\u{1680}\u{2000}-\u{200a}\u{2028}\u{2029}\u{202f}\u{205f}\u{3000}\u{feff}]");
    regex::Regex::new(&source).unwrap_or_else(|e| panic!("invalid built-in rule: {e}"))
}
