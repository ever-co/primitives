// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::compile;
use regex::Regex;
use std::sync::LazyLock;
use unicode_normalization::UnicodeNormalization;

pub(crate) const MASK: &str = "[redacted secret]";
const PEM: &str = "pem_private_key";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SecretMatch {
    pub pattern: &'static str,
    pub matched: &'static str,
    /// UTF-16 code units in the normalized input.
    pub index: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Redaction {
    pub cleaned: String,
    pub redactions: usize,
}

static RULES: LazyLock<Vec<(&str, Regex)>> = LazyLock::new(|| {
    vec![
        (
            "generic",
            compile(r"\b(sk-|key-|token-|Bearer\s+)[A-Za-z0-9_-]{10,}\b"),
        ),
        ("aws_access_key", compile(r"\bAKIA[A-Z0-9]{16}\b")),
        ("github_pat_classic", compile(r"\bghp_[A-Za-z0-9]{36,}\b")),
        ("github_oauth", compile(r"\bgho_[A-Za-z0-9]{36,}\b")),
        ("github_app_token", compile(r"\bghs_[A-Za-z0-9]{36,}\b")),
        (
            "github_fine_grained_pat",
            compile(r"\bgithub_pat_[A-Za-z0-9_]{30,}\b"),
        ),
        ("gitlab_pat", compile(r"\bglpat-[A-Za-z0-9_-]{20,}\b")),
        ("slack_token", compile(r"\bxox[bp]-[A-Za-z0-9-]{10,}\b")),
        ("generic_pat", compile(r"\bpat_[A-Za-z0-9]{30,}\b")),
        (
            "pem_private_key",
            compile(r"-----BEGIN ((?:RSA |EC |DSA |OPENSSH |PGP |ENCRYPTED )?PRIVATE KEY)-----"),
        ),
        ("google_api_key", compile(r"\bAIza[0-9A-Za-z_-]{35}\b")),
        (
            "stripe_secret_key",
            compile(r"\b(?:sk|rk)_(?:live|test)_[0-9A-Za-z]{16,}\b"),
        ),
        ("npm_token", compile(r"\bnpm_[A-Za-z0-9]{36,}\b")),
        ("huggingface_token", compile(r"\bhf_[A-Za-z0-9]{30,}\b")),
        (
            "jwt",
            compile(r"\beyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\b"),
        ),
        ("twilio_api_key", compile(r"\bSK[0-9a-fA-F]{32}\b")),
    ]
});

fn normalize(text: &str) -> String {
    static FORMAT: LazyLock<Regex> = LazyLock::new(|| compile(r"\p{Cf}"));
    let folded = text.nfkc().collect::<String>();
    FORMAT.replace_all(&folded, "").into_owned()
}

#[must_use]
pub fn scan_for_secrets(input: &str) -> Vec<SecretMatch> {
    let text = normalize(input);
    let mut matches = Vec::new();
    for (name, rule) in RULES.iter() {
        let (mut prev, mut units) = (0, 0);
        for span in rule.find_iter(&text) {
            units += text[prev..span.start()].encode_utf16().count();
            prev = span.start();
            matches.push(SecretMatch {
                pattern: name,
                matched: "…",
                index: units,
            });
        }
    }
    matches
}

#[must_use]
pub fn contains_secret(input: &str) -> bool {
    let text = normalize(input);
    RULES.iter().any(|(_, rule)| rule.is_match(&text))
}

// A missing or mismatched footer hides through the next opening or the end of the record.
// Search each disjoint segment once, even with many truncated blocks.
fn blocks(text: &str, rule: &Regex, count: &mut usize) -> String {
    let mut opens = rule.find_iter(text).peekable();
    let mut cursor = 0;
    let mut result = String::new();
    while let Some(header) = opens.next() {
        let limit = opens.peek().map_or(text.len(), |span| span.start());
        let end = header.as_str().replacen("BEGIN ", "END ", 1);
        result.push_str(&text[cursor..header.start()]);
        result.push_str(MASK);
        *count += 1;
        cursor = text[header.end()..limit]
            .find(&end)
            .map_or(limit, |at| header.end() + at + end.len());
    }
    result.push_str(&text[cursor..]);
    result
}

fn apply(input: &str) -> Redaction {
    let mut cleaned = input.to_owned();
    let mut redactions = 0;
    for (name, rule) in RULES.iter() {
        if *name == PEM {
            if rule.is_match(&cleaned) {
                cleaned = blocks(&cleaned, rule, &mut redactions);
            }
        } else if let std::borrow::Cow::Owned(next) =
            rule.replace_all(&cleaned, |_: &regex::Captures<'_>| {
                redactions += 1;
                MASK
            })
        {
            cleaned = next;
        }
    }
    Redaction {
        cleaned,
        redactions,
    }
}

#[must_use]
pub fn redact_secrets(input: &str) -> Redaction {
    let raw = apply(input);
    let normalized = normalize(input);
    if input != normalized {
        let alternate = apply(&normalized);
        if raw.redactions == 0 && alternate.redactions != 0 {
            return alternate;
        }
        if alternate.redactions != 0 && normalize(&raw.cleaned) != alternate.cleaned {
            return Redaction {
                cleaned: MASK.into(),
                redactions: 1,
            };
        }
    }
    raw
}
