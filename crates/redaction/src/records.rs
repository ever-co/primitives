// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const MASK: &str = "[REDACTED]";
pub const REDACTED_HEADERS: &[&str] = &[
    "authorization",
    "proxy-authorization",
    "cookie",
    "set-cookie",
    "x-api-key",
    "x-github-token",
    "x-hub-signature-256",
    "x-ever-works-signature",
    "idempotency-key",
    "x-signature",
    "x-ever-signature-256",
];
pub const REDACTED_BODY_FIELDS: &[&str] = &[
    "password",
    "token",
    "accessToken",
    "refreshToken",
    "secret",
    "apiKey",
    "agentPayment",
    "webhookSecret",
    "privateKey",
    "clientSecret",
    "signingKey",
    "encryptedSettings",
    "webhookToken",
    "installationToken",
];

/// Copy header data without revealing values of unknown shapes.
#[must_use]
pub fn redact_headers(input: &Value, extra: &[&str]) -> Value {
    let Some(headers) = input.as_object() else {
        return Value::Object(Default::default());
    };
    let hidden: BTreeSet<_> = REDACTED_HEADERS
        .iter()
        .chain(extra)
        .map(|name| name.to_lowercase())
        .collect();
    Value::Object(
        headers
            .iter()
            .map(|(name, value)| {
                let valid = value.is_string()
                    || value
                        .as_array()
                        .is_some_and(|items| items.iter().all(Value::is_string));
                let next = if !valid || hidden.contains(&name.to_lowercase()) {
                    Value::from(MASK)
                } else {
                    value.clone()
                };
                (name.clone(), next)
            })
            .collect(),
    )
}

fn sensitive(key: &str) -> bool {
    let lower = key.to_lowercase();
    ["secret", "key", "token", "password"]
        .iter()
        .any(|needle| lower.contains(needle))
        || REDACTED_BODY_FIELDS
            .iter()
            .any(|name| lower.eq_ignore_ascii_case(name))
}

/// Copy JSON with a maximum of 64 nested containers.
#[must_use]
pub fn redact_body(input: &Value) -> Value {
    fn visit(input: &Value, depth: usize) -> Value {
        match input {
            Value::Object(_) | Value::Array(_) if depth >= 64 => Value::from(MASK),
            Value::Object(fields) => Value::Object(
                fields
                    .iter()
                    .map(|(k, v)| {
                        let child = if sensitive(k) {
                            Value::from(MASK)
                        } else {
                            visit(v, depth + 1)
                        };
                        (k.clone(), child)
                    })
                    .collect(),
            ),
            Value::Array(items) => {
                Value::Array(items.iter().map(|child| visit(child, depth + 1)).collect())
            }
            other => other.clone(),
        }
    }
    visit(input, 0)
}

/// Mask overlapping occurrences. Four UTF-16 code units is the minimum literal length.
#[must_use]
pub fn redact_string(input: &str, secrets: &[&str]) -> String {
    let mut ends = BTreeMap::<usize, usize>::new();
    for &secret in secrets.iter().collect::<BTreeSet<_>>() {
        if secret.encode_utf16().take(4).count() < 4 {
            continue;
        }
        let mut start = 0;
        while let Some(offset) = input[start..].find(secret) {
            let at = start + offset;
            let end = ends.entry(at).or_default();
            *end = (*end).max(at + secret.len());
            start = input.ceil_char_boundary(at + 1);
        }
    }
    let mut output = String::new();
    let mut end = 0;
    for (at, next) in ends {
        if at >= end {
            output.push_str(&input[end..at]);
            output.push_str(MASK);
        }
        end = end.max(next);
    }
    output.push_str(&input[end..]);
    output
}
