// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use std::collections::HashSet;

/// Signed values between apps. A receiver checks them itself.
const PASSED: [&str; 7] = [
    "x-ever-client-ip",
    "x-ever-timestamp",
    "x-ever-signature",
    "x-ever-signature-256",
    "x-ever-delivery",
    "x-ever-token",
    "x-ever-email-signature",
];
const ALWAYS_REMOVED: [&str; 15] = [
    "connection",
    "keep-alive",
    "proxy-connection",
    "proxy-authorization",
    "transfer-encoding",
    "forwarded",
    "x-real-ip",
    "x-original-url",
    "x-rewrite-url",
    // Many apps read the address of the caller from these, and a caller can send them freely.
    "cf-connecting-ip",
    "true-client-ip",
    "x-client-ip",
    "x-cluster-client-ip",
    "fastly-client-ip",
    // Some programs take their own outgoing proxy from this one.
    "proxy",
];
const OTHER_METHOD: [&str; 3] = [
    "x-http-method-override",
    "x-http-method",
    "x-method-override",
];
const TOKEN: &[u8] = b"evg_";

#[derive(Clone, Copy, Debug, Default)]
pub struct HeaderRules<'a> {
    /// More names that never come from outside: those the app trusts from its gateway, and those that
    /// steer the hosting platform.
    pub refused_names: &'a [&'a str],
    /// The gateway accepted the upgrade of this request, so `Upgrade` is forwarded.
    pub upgrade: bool,
    /// The route is public, so a field that names another method than the one decided on is removed.
    pub public_route: bool,
}

/// What an `Authorization` value is for.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Authorization<'a> {
    /// Verify this token. It is never forwarded.
    Gateway(&'a str),
    /// A gateway token in a form that is never accepted. Answer as to a wrong token.
    Misplaced,
    /// A value of the app.
    App,
}

pub(crate) fn trim(text: &str) -> &str {
    text.trim_matches([' ', '\t'])
}

/// Some servers give an app `X-Name` and `X_Name` under one key, so both are compared as one.
fn comparable(name: &str) -> String {
    name.to_ascii_lowercase().replace('_', "-")
}

fn token_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"._~+/-".contains(&byte)
}

fn decode_base64(text: &[u8]) -> Vec<u8> {
    let mut output = Vec::with_capacity(text.len());
    let mut bits = 0_u32;
    let mut count = 0;
    for &byte in text {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => break,
        };
        bits = (bits << 6) | u32::from(value);
        count += 6;
        if count >= 8 {
            count -= 8;
            output.push((bits >> count) as u8);
            bits &= (1 << count) - 1;
        }
    }
    output
}

fn holds_token(text: &[u8]) -> bool {
    text.windows(TOKEN.len())
        .enumerate()
        .any(|(at, window)| window == TOKEN && (at == 0 || !token_byte(text[at - 1])))
}

/// The credentials after a scheme, whatever its letter case.
fn credentials<'a>(value: &'a [u8], scheme: &str) -> Option<&'a [u8]> {
    let (name, rest) = value.split_at_checked(scheme.len())?;
    let start = rest.iter().position(|&b| b != b' ').unwrap_or(rest.len());
    (name.eq_ignore_ascii_case(scheme.as_bytes()) && start > 0).then(|| &rest[start..])
}

/// Tell a token of this gateway from a value of the app. A gateway token is never forwarded, in any
/// form.
#[must_use]
pub fn read_authorization(value: &[u8]) -> Authorization<'_> {
    if let Some(token) = credentials(value, "bearer") {
        let end = token
            .iter()
            .rposition(|&b| b != b'=')
            .map_or(0, |at| at + 1);
        if end > TOKEN.len()
            && token.starts_with(TOKEN)
            && token[..end].iter().copied().all(token_byte)
            && let Ok(text) = str::from_utf8(token)
        {
            return Authorization::Gateway(text);
        }
    }
    let basic = credentials(value, "basic").map(decode_base64);
    if holds_token(value) || basic.is_some_and(|text| holds_token(&text)) {
        Authorization::Misplaced
    } else {
        Authorization::App
    }
}

/// Keep the fields of an outside request that the app may see, in their order. Cookies are handled
/// separately. Add the fields of the gateway afterwards.
#[must_use]
pub fn filter_request_headers<'a, N, V>(
    fields: &'a [(N, V)],
    rules: &HeaderRules<'_>,
) -> Vec<&'a (N, V)>
where
    N: AsRef<str>,
    V: AsRef<[u8]>,
{
    let mut refused: HashSet<String> = rules.refused_names.iter().map(|n| comparable(n)).collect();
    for (name, value) in fields {
        if comparable(name.as_ref()) == "connection" {
            let options = String::from_utf8_lossy(value.as_ref());
            refused.extend(options.split(',').map(|option| comparable(trim(option))));
        }
    }
    let passes = |(name, value): &&'a (N, V)| {
        let raw = name.as_ref();
        if raw.is_empty() || !raw.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return false;
        }
        let name = comparable(raw);
        if name == "upgrade" {
            return rules.upgrade;
        }
        let own = name.starts_with("x-ever-")
            && !PASSED.contains(&name.as_str())
            && !name.starts_with("x-ever-works-");
        !(own
            || refused.contains(&name)
            || ALWAYS_REMOVED.contains(&name.as_str())
            || (rules.public_route && OTHER_METHOD.contains(&name.as_str()))
            || name.starts_with("x-forwarded-"))
            && (name != "authorization" || read_authorization(value.as_ref()) == Authorization::App)
    };
    fields.iter().filter(passes).collect()
}
