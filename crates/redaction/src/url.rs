// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::compile;
use regex::Regex;
use std::sync::LazyLock;

pub const REDACTED_MARKER: &str = "[redacted]";
static SHARE: LazyLock<Regex> = LazyLock::new(|| compile(r"(/share/)[A-Za-z0-9_-]{16,}"));
static QUERY: LazyLock<Regex> =
    LazyLock::new(|| compile(r"([?&;](?i-u:token|view_?session)=)[^&#\s]*"));
static BEARER: LazyLock<Regex> =
    LazyLock::new(|| compile(r"(\b(?i-u:Bearer)\s+)[A-Za-z0-9._~+/=-]+"));
static FIELD: LazyLock<Regex> = LazyLock::new(|| {
    compile(
        r#"("(?i-u:token|viewSession|view_session)"\s*:\s*")(?:[^"\\]|\\[^\r\n\u{2028}\u{2029}])*(")"#,
    )
});

fn replace_first(rule: &Regex, text: &str) -> String {
    rule.replace_all(text, |caps: &regex::Captures<'_>| {
        format!("{}{REDACTED_MARKER}", &caps[1])
    })
    .into_owned()
}

#[must_use]
pub fn redact_secret_url(text: &str) -> String {
    replace_first(&QUERY, &replace_first(&SHARE, text))
}

#[must_use]
pub fn redact_secret_value(text: &str) -> String {
    let masked = replace_first(&BEARER, &redact_secret_url(text));
    FIELD
        .replace_all(&masked, |caps: &regex::Captures<'_>| {
            format!("{}{REDACTED_MARKER}{}", &caps[1], &caps[2])
        })
        .into_owned()
}
