// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::{compile, patterns::MASK, redact_secrets};
use regex::{Captures, Regex};
use serde_json::Value;
use std::sync::LazyLock;

static USERINFO: LazyLock<Regex> = LazyLock::new(|| compile(r"://[^/\s:@]+:[^/\s@]+@"));
static PREFIX: LazyLock<Regex> = LazyLock::new(|| {
    compile(
        r"\b(?:(?:sk|rk|tvly|fc|ghp|gho|ghs|ghu|ghr|github_pat|glpat|xox[abpr]|hf|npm|pat)[-_]|AIza)[A-Za-z0-9_-]*(?:\*+|…+|\.{3,})(?:[A-Za-z0-9_-]+(?:\*+|…+|\.{3,}))*[A-Za-z0-9_-]*",
    )
});
static KEY: LazyLock<Regex> = LazyLock::new(|| compile(r"\btvly-[A-Za-z0-9_-]{10,}"));
static AUTH: LazyLock<Regex> =
    LazyLock::new(|| compile(r"\b(Bearer|Basic)(\s+)([A-Za-z0-9._~+/=-]+)"));
static STARS: LazyLock<Regex> = LazyLock::new(|| compile(r"\*{3,}[A-Za-z0-9_-]{2,8}\b"));
static DOTS: LazyLock<Regex> = LazyLock::new(|| compile(r"(?:…|\.{3})[A-Za-z0-9_-]{2,8}\b"));
static WORD: LazyLock<Regex> = LazyLock::new(|| {
    compile(
        r"\b(?:(?i-u:api)[\s_-]?(?i-u:keys?)|(?i-u:keys?|tokens?|secrets?|credentials?|passwords?|authorization))\b",
    )
});
static RUN: LazyLock<Regex> = LazyLock::new(|| compile(r"[A-Za-z0-9+/=_-]{24,}"));
const PROSE: &[&str] = &[
    "auth",
    "authentication",
    "authorization",
    "credential",
    "credentials",
    "header",
    "is",
    "or",
    "realm",
    "scheme",
    "token",
    "tokens",
];

fn mask_run(run: &str) -> &str {
    let mut segments = run.split(['-', '_', '/']);
    if segments.clone().any(|s| {
        s.len() >= 32
            && s.bytes().all(|b| b.is_ascii_hexdigit())
            && s.bytes().any(|b| b.is_ascii_digit())
    }) {
        return MASK;
    }
    let mixed = run.bytes().any(|c| c.is_ascii_uppercase())
        && run.bytes().any(|c| c.is_ascii_lowercase())
        && run.bytes().any(|c| c.is_ascii_digit());
    if mixed && segments.any(|s| s.len() >= 16) {
        MASK
    } else {
        run
    }
}

fn mask_addresses(text: &str) -> String {
    let mut out = String::new();
    let mut cursor = 0;
    for m in USERINFO.find_iter(text) {
        let mut scheme = text[..m.start()]
            .bytes()
            .rev()
            .take_while(|c| c.is_ascii_alphanumeric() || b"+.-".contains(c));
        if scheme.any(|c| c.is_ascii_alphabetic()) {
            out.push_str(&text[cursor..m.start()]);
            out.push_str("://***:***@");
            cursor = m.end();
        }
    }
    out.push_str(&text[cursor..]);
    out
}

#[must_use]
pub fn redact_error_text(text: &str) -> String {
    let urls = mask_addresses(text);
    let prefix = PREFIX.replace_all(&urls, MASK);
    let keys = KEY.replace_all(&prefix, MASK);
    let auth = AUTH.replace_all(&keys, |caps: &Captures<'_>| {
        if PROSE.iter().any(|word| caps[3].eq_ignore_ascii_case(word)) {
            caps[0].to_owned()
        } else {
            format!("{}{}{MASK}", &caps[1], &caps[2])
        }
    });
    let cleaned = redact_secrets(&auth).cleaned;
    let stars = STARS.replace_all(&cleaned, MASK);
    let mut filtered = String::new();
    let mut cursor = 0;
    if WORD.is_match(&stars) {
        for m in DOTS.find_iter(&stars) {
            if m.as_str().starts_with('.') && stars[..m.start()].ends_with('.') {
                continue;
            }
            filtered.push_str(&stars[cursor..m.start()]);
            filtered.push_str(MASK);
            cursor = m.end();
        }
    }
    filtered.push_str(&stars[cursor..]);
    RUN.replace_all(&filtered, |caps: &Captures<'_>| {
        mask_run(&caps[0]).to_owned()
    })
    .into_owned()
}

fn filter(value: Option<&mut Value>) {
    if let Some(Value::String(text)) = value {
        *text = redact_error_text(text);
    }
}

/// Filter selected fields of an owned diagnostic report. Preserve unrelated metadata.
#[must_use]
pub fn redact_generation_text(mut value: Value) -> Value {
    for name in ["error", "errorMessage"] {
        filter(value.get_mut(name));
    }
    if let Some(Value::Array(warnings)) = value.get_mut("warnings") {
        for item in warnings {
            filter(Some(item));
        }
    }
    for name in ["logs", "recentLogs"] {
        if let Some(Value::Array(entries)) = value.get_mut(name) {
            for entry in entries {
                filter(entry.get_mut("message"));
            }
        }
    }
    value
}
