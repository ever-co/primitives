// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::path::{BadPath, escape, normalize_path};

#[derive(Clone, Copy, Debug)]
pub struct PublicRoute<'a> {
    /// An exact path, or a prefix that ends in `/*`.
    pub path: &'a str,
    /// Method names in upper case. GET also covers HEAD. `None` stands for GET.
    pub methods: Option<&'a [&'a str]>,
    /// The app checks the caller itself, so no session is looked at.
    pub token_only: bool,
}

impl<'a> PublicRoute<'a> {
    #[must_use]
    pub const fn new(path: &'a str, methods: &'a [&'a str]) -> Self {
        Self {
            path,
            methods: Some(methods),
            token_only: false,
        }
    }

    fn allows(&self, method: &str) -> bool {
        let methods = self.methods.unwrap_or(&["GET"]);
        methods.contains(&method) || (method == "HEAD" && methods.contains(&"GET"))
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PathRules<'a> {
    pub public_routes: &'a [PublicRoute<'a>],
    /// Paths that only the gateway may call, such as those of events, incoming mail and schedules.
    pub closed_paths: &'a [&'a str],
}

/// `Gateway` is answered by the gateway and `Closed` as if nothing were there. The others go to the app.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PathKind {
    Gateway,
    Closed,
    Public,
    Private,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RouteDecision {
    /// The one form to decide on and to forward.
    pub path: String,
    pub kind: PathKind,
    pub token_only: bool,
}

fn is_reserved(path: &[u8]) -> bool {
    let rest = path.strip_prefix(b"/.ever");
    rest.is_some_and(|rest| rest.is_empty() || rest.starts_with(b"/"))
}

/// The part before the star of a prefix route.
fn prefix(route: &str) -> Option<&str> {
    route.strip_suffix('*').filter(|base| base.ends_with('/'))
}

/// Check the form of a public route. The root, everything below it and the reserved paths are never
/// public. An empty segment and a path parameter are refused, because some servers drop them and so
/// read another path.
#[must_use]
pub fn is_public_route_path(path: &str) -> bool {
    let base = prefix(path).unwrap_or(path);
    base != "/"
        && ["*", "//", ";", "%2F", "%3B"]
            .iter()
            .all(|part| !base.contains(part))
        && !is_reserved(&lenient(base))
        && normalize_path(base).is_ok_and(|normal| normal == base)
}

/// The most lenient reading an app could give a path: every escape decoded, empty segments and path
/// parameters dropped, letter case ignored. It only ever closes or refuses a path.
fn lenient(path: &str) -> Vec<u8> {
    let mut text = Vec::with_capacity(path.len());
    let mut rest = path.as_bytes();
    while let Some(&byte) = rest.first() {
        let decoded = escape(rest);
        text.push(decoded.unwrap_or(byte).to_ascii_lowercase());
        rest = &rest[if decoded.is_some() { 3 } else { 1 }..];
    }
    let mut out = Vec::with_capacity(text.len());
    for segment in text.split(|&b| b == b'/') {
        let name = segment.split(|&b| b == b';').next().unwrap_or(segment);
        if !name.is_empty() {
            out.push(b'/');
            out.extend_from_slice(name);
        }
    }
    out
}

/// Decide what the path of a request is before any session or policy is read.
pub fn route_path(
    raw: &str,
    method: &str,
    rules: &PathRules<'_>,
) -> Result<RouteDecision, BadPath> {
    let path = normalize_path(raw)?;
    let wide = lenient(&path);
    let escaped_slash = path.contains("%2F");
    let decide = |path, kind, token_only| {
        Ok(RouteDecision {
            path,
            kind,
            token_only,
        })
    };

    let is_ours = is_reserved(path.as_bytes());
    // In another spelling a server behind the gateway could take the path for one of the gateway.
    if is_reserved(&wide) && (escaped_slash || !is_ours) {
        return Err(BadPath);
    }
    if is_ours {
        return decide(path, PathKind::Gateway, false);
    }
    if rules
        .closed_paths
        .iter()
        .any(|closed| lenient(closed) == wide)
    {
        return decide(path, PathKind::Closed, false);
    }

    let mut best: Option<(usize, bool)> = None;
    for route in rules.public_routes {
        let base = prefix(route.path);
        let covered = base.map_or(path == route.path, |base| path.starts_with(base));
        if !covered || !is_public_route_path(route.path) {
            continue;
        }
        if escaped_slash {
            return Err(BadPath);
        }
        let weight = base.map_or(usize::MAX, str::len);
        if route.allows(method) && best.is_none_or(|(rank, _)| weight > rank) {
            best = Some((weight, route.token_only));
        }
    }
    match best {
        Some((_, token_only)) => decide(path, PathKind::Public, token_only),
        None => decide(path, PathKind::Private, false),
    }
}
