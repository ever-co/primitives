// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::headers::trim;
use std::fmt;

const WEB: [&str; 3] = ["__Host-ever_app", "__Host-ever_home", "__Host-ever_state"];
const LOCAL: [&str; 3] = ["ever_app_local", "ever_home_local", "ever_state_local"];

/// Plain HTTP on one computer has no `__Host-` cookies, so a local gateway uses names of its own.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CookieProfile {
    #[default]
    Web,
    Local,
}

/// A cookie of the gateway stands twice in one request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BadCookie;

impl BadCookie {
    #[must_use]
    pub const fn code(self) -> &'static str {
        "bad_cookie"
    }
}
impl fmt::Display for BadCookie {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}
impl std::error::Error for BadCookie {}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Cookies<'a> {
    /// The session of this app.
    pub app: Option<&'a str>,
    /// The session of the home.
    pub home: Option<&'a str>,
    /// The running sign-in.
    pub state: Option<&'a str>,
    /// The cookies of the app, as one header value.
    pub forward: Option<String>,
}

fn has_prefix(text: &str, prefix: &str) -> bool {
    text.get(..prefix.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(prefix))
}

/// Take a name, or a whole pair whose name comes first.
fn reserved(text: &str) -> bool {
    let name = trim(text.split('=').next().unwrap_or(text));
    has_prefix(text, "__Host-ever_")
        || has_prefix(text, "__Secure-ever_")
        || LOCAL.iter().any(|own| name.eq_ignore_ascii_case(own))
}

/// Separate the cookies of the gateway from those of the app. A doubled gateway cookie is refused.
pub fn split_cookies<'a>(
    headers: &[&'a str],
    profile: CookieProfile,
) -> Result<Cookies<'a>, BadCookie> {
    let mut own: Vec<(&str, &'a str)> = Vec::new();
    let mut kept = Vec::new();
    let pairs = headers.iter().flat_map(|header| header.split(';'));
    for pair in pairs.map(trim).filter(|pair| !pair.is_empty()) {
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        let name = trim(name);
        if WEB.contains(&name) || LOCAL.contains(&name) {
            if own.iter().any(|&(known, _)| known == name) {
                return Err(BadCookie);
            }
            own.push((name, trim(value)));
        }
        if !reserved(name) {
            kept.push(pair);
        }
    }
    let names = match profile {
        CookieProfile::Web => WEB,
        CookieProfile::Local => LOCAL,
    };
    let [app, home, state] = names.map(|wanted| {
        own.iter()
            .find(|&&(name, _)| name == wanted)
            .map(|&(_, value)| value)
    });
    Ok(Cookies {
        app,
        home,
        state,
        forward: (!kept.is_empty()).then(|| kept.join("; ")),
    })
}

/// Check one `Set-Cookie` value of an app. `None` means that it must be dropped, because the name
/// belongs to the gateway. A `Domain` attribute is removed, so that the cookie stays on the host of
/// the app.
#[must_use]
pub fn filter_set_cookie(value: &str) -> Option<String> {
    let mut parts = value.split(';');
    let pair = parts.next().unwrap_or_default();
    // Browsers send a cookie without a name as its bare value, which would then read as a name.
    if reserved(pair.trim_start_matches([' ', '\t', '='])) {
        return None;
    }
    let is_domain = |attribute: &&str| {
        let name = attribute.split('=').next().unwrap_or(attribute);
        trim(name).eq_ignore_ascii_case("domain")
    };
    let mut kept = vec![pair];
    kept.extend(parts.filter(|attribute| !is_domain(attribute)));
    Some(kept.join(";"))
}
