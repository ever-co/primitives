// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::headers::trim;
use crate::origins::normalize_origin;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ResourcePolicy {
    #[default]
    SameOrigin,
    CrossOrigin,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct AnswerRules<'a> {
    /// `https` origins whose pages may show the app in a frame, besides its own.
    pub frameable: &'a [&'a str],
    pub resource_policy: ResourcePolicy,
}

fn limits_frames(name: &str, value: &str) -> bool {
    if name.eq_ignore_ascii_case("x-frame-options") {
        let value = trim(value);
        return value.eq_ignore_ascii_case("deny") || value.eq_ignore_ascii_case("sameorigin");
    }
    name.eq_ignore_ascii_case("content-security-policy")
        && value.split([';', ',']).any(|directive| {
            let word = trim(directive).split([' ', '\t']).next();
            word.is_some_and(|word| word.eq_ignore_ascii_case("frame-ancestors"))
        })
}

/// The fields to add to an answer on a route that is not public. What the app set itself stays as it
/// is.
#[must_use]
pub fn protective_headers<N, V>(
    fields: &[(N, V)],
    rules: &AnswerRules<'_>,
) -> Vec<(&'static str, String)>
where
    N: AsRef<str>,
    V: AsRef<[u8]>,
{
    let has = |wanted: &str| {
        fields
            .iter()
            .any(|(name, _)| name.as_ref().eq_ignore_ascii_case(wanted))
    };
    let mut added = Vec::new();
    if !has("cross-origin-resource-policy") {
        let policy = match rules.resource_policy {
            ResourcePolicy::SameOrigin => "same-origin",
            ResourcePolicy::CrossOrigin => "cross-origin",
        };
        added.push(("Cross-Origin-Resource-Policy", policy.to_owned()));
    }
    if !has("x-content-type-options") {
        added.push(("X-Content-Type-Options", "nosniff".to_owned()));
    }
    let limited = fields.iter().any(|(name, value)| {
        limits_frames(name.as_ref(), &String::from_utf8_lossy(value.as_ref()))
    });
    if !limited {
        let mut policy = "frame-ancestors 'self'".to_owned();
        let others = rules
            .frameable
            .iter()
            .filter_map(|raw| normalize_origin(raw));
        for origin in others.filter(|origin| origin.starts_with("https://")) {
            policy.push(' ');
            policy.push_str(&origin);
        }
        added.push(("Content-Security-Policy", policy));
    }
    added
}
