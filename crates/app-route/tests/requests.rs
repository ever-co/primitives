// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_app_route::*;
use serde::Deserialize;

type Failure = Box<dyn std::error::Error>;

macro_rules! vectors {
    ($file:literal) => {
        serde_json::from_str(include_str!(concat!(
            "../../../spec/app-route/vectors/",
            $file
        )))
    };
}

fn strs(list: &[String]) -> Vec<&str> {
    list.iter().map(String::as_str).collect()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Headers {
    authorization: Vec<AuthorizationCase>,
    filters: Vec<Filter>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AuthorizationCase {
    #[serde(default, rename = "note")]
    _note: String,
    value: String,
    owner: String,
    token: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Filter {
    note: String,
    fields: Vec<(String, String)>,
    #[serde(default)]
    refused_names: Vec<String>,
    #[serde(default)]
    upgrade: bool,
    #[serde(default)]
    public_route: bool,
    kept: Vec<usize>,
}

#[test]
fn headers() -> Result<(), Failure> {
    let rows: Headers = vectors!("headers.json")?;
    assert_eq!((rows.authorization.len(), rows.filters.len()), (18, 19));
    for row in rows.authorization {
        let expected = match (row.owner.as_str(), row.token.as_deref()) {
            ("gateway", Some(token)) => Authorization::Gateway(token),
            ("gateway", None) => Authorization::Misplaced,
            ("app", None) => Authorization::App,
            _ => return Err("invalid fixture".into()),
        };
        assert_eq!(read_authorization(row.value.as_bytes()), expected);
        let fields = [("Authorization", row.value.as_str())];
        let kept = filter_request_headers(&fields, &HeaderRules::default()).len();
        assert_eq!(kept == 1, expected == Authorization::App);
    }
    for row in rows.filters {
        let names = strs(&row.refused_names);
        let rules = HeaderRules {
            refused_names: &names,
            upgrade: row.upgrade,
            public_route: row.public_route,
        };
        let expected: Vec<_> = row.kept.iter().map(|&index| &row.fields[index]).collect();
        let kept = filter_request_headers(&row.fields, &rules);
        assert_eq!(kept, expected, "{}", row.note);
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CookieRows {
    requests: Vec<CookieRequest>,
    responses: Vec<CookieAnswer>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CookieRequest {
    note: String,
    profile: Option<String>,
    headers: Vec<String>,
    code: Option<String>,
    app: Option<String>,
    home: Option<String>,
    state: Option<String>,
    forward: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CookieAnswer {
    note: String,
    value: String,
    result: Option<String>,
}

#[test]
fn cookies() -> Result<(), Failure> {
    let rows: CookieRows = vectors!("cookies.json")?;
    assert_eq!((rows.requests.len(), rows.responses.len()), (22, 18));
    for row in rows.requests {
        let profile = match row.profile.as_deref() {
            None => CookieProfile::Web,
            Some("local") => CookieProfile::Local,
            Some(other) => return Err(format!("unknown profile {other}").into()),
        };
        let headers = strs(&row.headers);
        let result = split_cookies(&headers, profile).map_err(|error| error.to_string());
        let expected = row.code.map_or(
            Ok(Cookies {
                app: row.app.as_deref(),
                home: row.home.as_deref(),
                state: row.state.as_deref(),
                forward: row.forward,
            }),
            Err,
        );
        assert_eq!(result, expected, "{}", row.note);
    }
    for row in rows.responses {
        assert_eq!(filter_set_cookie(&row.value), row.result, "{}", row.note);
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Addresses {
    ranges: Vec<RangeCase>,
    callers: Vec<Caller>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RangeCase {
    range: String,
    valid: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Caller {
    note: String,
    peer: Option<String>,
    #[serde(default)]
    ranges: Vec<String>,
    #[serde(default)]
    local_socket: bool,
    forwarded: Vec<String>,
    caller: Option<String>,
}

#[test]
fn addresses() -> Result<(), Failure> {
    let rows: Addresses = vectors!("addresses.json")?;
    assert_eq!((rows.ranges.len(), rows.callers.len()), (19, 32));
    for row in rows.ranges {
        assert_eq!(is_address_range(&row.range), row.valid, "{}", row.range);
    }
    for row in rows.callers {
        let ranges = strs(&row.ranges);
        let entry = TrustedEntry {
            ranges: &ranges,
            local_socket: row.local_socket,
        };
        let peer = row.peer.as_deref().map_or(Peer::LocalSocket, Peer::Address);
        let caller = caller_address(peer, &strs(&row.forwarded), &entry);
        assert_eq!(caller.map(|a| a.to_string()), row.caller, "{}", row.note);
    }
    Ok(())
}
