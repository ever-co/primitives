// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::headers::trim;
use crate::host::normalize_host;
use std::fmt;

/// Look up another app of the same gateway by its host. `Some` tells whether it has a grant to this
/// app. `None` means that the host is no app.
pub type PeerLookup<'a> = dyn Fn(&str) -> Option<bool> + 'a;

#[derive(Clone, Copy)]
pub struct OriginRules<'a> {
    /// The web origin of the app, such as `https://notes.example.com`.
    pub own: &'a str,
    pub peer: &'a PeerLookup<'a>,
    /// `https` origins of other sites whose pages may call the app.
    pub listed: &'a [&'a str],
}

#[derive(Clone, Copy, Debug, Default)]
pub struct OriginRequest<'a> {
    pub method: &'a str,
    /// The request asks for a WebSocket or another upgrade.
    pub upgrade: bool,
    /// The values as received. `None` when the field is absent.
    pub origin: Option<&'a str>,
    pub fetch_site: Option<&'a str>,
    /// The gateway acts on a bearer token and not on a cookie.
    pub bearer: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OriginRefusal {
    OriginRefused,
    CrossAppDenied,
}

impl OriginRefusal {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::OriginRefused => "origin_refused",
            Self::CrossAppDenied => "cross_app_denied",
        }
    }
}
impl fmt::Display for OriginRefusal {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}
impl std::error::Error for OriginRefusal {}

#[derive(Clone, Copy, Debug, Default)]
pub struct PreflightRequest<'a> {
    pub method: &'a str,
    pub origin: Option<&'a str>,
    /// `Access-Control-Request-Method` and `Access-Control-Request-Headers`. `None` when absent.
    pub request_method: Option<&'a str>,
    pub request_headers: Option<&'a str>,
}

/// Who answers the question a browser asks before a request to another origin.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AnsweredBy {
    #[default]
    Gateway,
    App,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Preflight {
    /// This is an ordinary request.
    None,
    /// The app answers preflights itself. Forward this one without a person.
    Forward,
    /// Answer 204 with these fields.
    Allow(Vec<(&'static str, String)>),
    /// Answer 403 with this code.
    Refuse(OriginRefusal),
}

struct WebOrigin {
    https: bool,
    host: String,
    /// Empty for the standard port of the scheme.
    port: String,
}

impl WebOrigin {
    fn parse(raw: &str) -> Option<Self> {
        let (scheme, authority) = raw.split_once("://")?;
        let https = scheme.eq_ignore_ascii_case("https");
        if !https && !scheme.eq_ignore_ascii_case("http") {
            return None;
        }
        let host = normalize_host(authority)?;
        let port = authority.split_once(':').map_or("", |(_, port)| port);
        let standard = if https { "443" } else { "80" };
        let port = if port == standard { "" } else { port };
        Some(Self {
            https,
            host,
            port: port.to_owned(),
        })
    }
}

impl fmt::Display for WebOrigin {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let scheme = if self.https { "https" } else { "http" };
        write!(out, "{scheme}://{}", self.host)?;
        if !self.port.is_empty() {
            write!(out, ":{}", self.port)?;
        }
        Ok(())
    }
}

/// Write a web origin in the form used for comparison: lower case, without the standard port of its
/// scheme. `None` stands for anything else, also for the opaque origin `null`.
#[must_use]
pub fn normalize_origin(raw: &str) -> Option<String> {
    WebOrigin::parse(raw).map(|origin| origin.to_string())
}

fn is_read(method: &str) -> bool {
    matches!(method, "GET" | "HEAD" | "OPTIONS")
}

fn decide(raw: &str, rules: &OriginRules<'_>) -> Result<(), OriginRefusal> {
    use OriginRefusal::{CrossAppDenied, OriginRefused};
    let origin = WebOrigin::parse(raw).ok_or(OriginRefused)?;
    let own = WebOrigin::parse(rules.own).ok_or(OriginRefused)?;
    // Apps of one gateway share its scheme and port. Another port is another program.
    if origin.https == own.https && origin.port == own.port {
        if origin.host == own.host {
            return Ok(());
        }
        if let Some(grant) = (rules.peer)(&origin.host) {
            return if grant { Ok(()) } else { Err(CrossAppDenied) };
        }
    }
    let text = origin.to_string();
    let listed = origin.https
        && rules
            .listed
            .iter()
            .any(|entry| normalize_origin(entry).as_ref() == Some(&text));
    if listed { Ok(()) } else { Err(OriginRefused) }
}

/// Decide whether a page may send this request to the app. Apply it to every request before a
/// session is used. Being on the same site is never a reason to pass.
pub fn check_origin(
    request: &OriginRequest<'_>,
    rules: &OriginRules<'_>,
) -> Result<(), OriginRefusal> {
    if is_read(request.method) && !request.upgrade {
        return Ok(());
    }
    let passes = match (request.origin, request.fetch_site) {
        (Some(origin), _) => return decide(origin, rules),
        (None, Some(site)) => matches!(site, "same-origin" | "none"),
        (None, None) => request.bearer,
    };
    passes.then_some(()).ok_or(OriginRefusal::OriginRefused)
}

/// Check a request to a page of the gateway itself. A change is accepted only from a page of the same
/// origin that sent the form token of the session.
pub fn check_own_page(
    method: &str,
    origin: Option<&str>,
    own: &str,
    valid_form_token: bool,
) -> Result<(), OriginRefusal> {
    let same = || {
        let page = normalize_origin(origin?)?;
        Some(page == normalize_origin(own)?)
    };
    if is_read(method) || (valid_form_token && same() == Some(true)) {
        Ok(())
    } else {
        Err(OriginRefusal::OriginRefused)
    }
}

/// The fields that let an allowed origin read an answer of the gateway itself. Empty for any other
/// origin.
#[must_use]
pub fn readable_by(origin: Option<&str>, rules: &OriginRules<'_>) -> Vec<(&'static str, String)> {
    match origin {
        Some(origin) if decide(origin, rules).is_ok() => vec![
            ("Access-Control-Allow-Origin", origin.to_owned()),
            ("Access-Control-Allow-Credentials", "true".to_owned()),
            ("Vary", "Origin".to_owned()),
        ],
        _ => Vec::new(),
    }
}

fn is_token(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+.^_`|~-".contains(&b))
}

/// Answer the question a browser asks before a request to another origin. It needs no session.
#[must_use]
pub fn answer_preflight(
    request: &PreflightRequest<'_>,
    rules: &OriginRules<'_>,
    answered_by: AnsweredBy,
) -> Preflight {
    let Some(method) = request
        .request_method
        .filter(|_| request.method == "OPTIONS")
    else {
        return Preflight::None;
    };
    if answered_by == AnsweredBy::App {
        return Preflight::Forward;
    }
    let names = request.request_headers.unwrap_or_default().split(',');
    let names: Vec<&str> = names.map(trim).filter(|name| !name.is_empty()).collect();
    let origin = request.origin.unwrap_or_default();
    if let Err(code) = decide(origin, rules) {
        return Preflight::Refuse(code);
    }
    if !is_token(method) || !names.iter().all(|name| is_token(name)) {
        return Preflight::Refuse(OriginRefusal::OriginRefused);
    }
    let mut headers = vec![
        ("Access-Control-Allow-Origin", origin.to_owned()),
        ("Access-Control-Allow-Credentials", "true".to_owned()),
        ("Access-Control-Allow-Methods", method.to_owned()),
    ];
    if !names.is_empty() {
        headers.push(("Access-Control-Allow-Headers", names.join(", ")));
    }
    headers.push((
        "Vary",
        "Origin, Access-Control-Request-Method, Access-Control-Request-Headers".to_owned(),
    ));
    Preflight::Allow(headers)
}
