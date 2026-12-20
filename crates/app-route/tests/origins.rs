// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_app_route::*;
use serde::Deserialize;
use std::collections::HashMap;

type Failure = Box<dyn std::error::Error>;
type Fields = Vec<(String, String)>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Vectors {
    normal: Vec<Normal>,
    rules: HashMap<String, Rules>,
    requests: Vec<Request>,
    own_pages: Vec<OwnPage>,
    preflights: Vec<PreflightCase>,
    readable: Vec<Readable>,
    answers: Vec<AppAnswer>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Normal {
    raw: String,
    origin: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    #[serde(rename = "self")]
    own: String,
    peers: HashMap<String, bool>,
    granted: bool,
    listed: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Request {
    note: String,
    rules: String,
    method: String,
    #[serde(default)]
    upgrade: bool,
    origin: Option<String>,
    fetch_site: Option<String>,
    #[serde(default)]
    bearer: bool,
    code: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct OwnPage {
    note: String,
    method: String,
    origin: Option<String>,
    form_token: bool,
    code: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct PreflightCase {
    note: String,
    rules: String,
    answered_by: Option<String>,
    method: String,
    origin: Option<String>,
    request_method: Option<String>,
    request_headers: Option<String>,
    kind: String,
    code: Option<String>,
    allow_methods: Option<String>,
    allow_headers: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Readable {
    note: String,
    rules: String,
    origin: Option<String>,
    allowed: bool,
    vary: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct AppAnswer {
    note: String,
    rules: String,
    answered_by: Option<String>,
    origin: Option<String>,
    fields: Fields,
    result: Fields,
}

fn party(name: Option<&str>) -> Result<AnsweredBy, Failure> {
    match name {
        None => Ok(AnsweredBy::Gateway),
        Some("app") => Ok(AnsweredBy::App),
        Some(other) => Err(format!("unknown party {other}").into()),
    }
}

impl Rules {
    fn with<T>(&self, run: impl FnOnce(&OriginRules<'_>) -> T) -> T {
        let listed: Vec<&str> = self.listed.iter().map(String::as_str).collect();
        run(&OriginRules {
            own: &self.own,
            peer: &|host| self.peers.get(host).copied(),
            granted: self.granted,
            listed: &listed,
        })
    }
}

fn code(result: Result<(), OriginRefusal>) -> Option<String> {
    result.err().map(|refusal| refusal.to_string())
}

fn reading(origin: &str) -> Vec<(&'static str, String)> {
    vec![
        ("Access-Control-Allow-Origin", origin.to_owned()),
        ("Access-Control-Allow-Credentials", "true".to_owned()),
    ]
}

#[test]
fn origins() -> Result<(), Failure> {
    let rows: Vectors =
        serde_json::from_str(include_str!("../../../spec/app-route/vectors/origins.json"))?;
    let counts = [
        rows.normal.len(),
        rows.requests.len(),
        rows.own_pages.len(),
        rows.preflights.len(),
        rows.readable.len(),
        rows.answers.len(),
    ];
    assert_eq!(counts, [23, 41, 7, 15, 11, 45]);

    for row in &rows.normal {
        assert_eq!(normalize_origin(&row.raw), row.origin, "{}", row.raw);
    }
    for row in &rows.requests {
        let request = OriginRequest {
            method: &row.method,
            upgrade: row.upgrade,
            origin: row.origin.as_deref(),
            fetch_site: row.fetch_site.as_deref(),
            bearer: row.bearer,
        };
        let result = rows.rules[&row.rules].with(|rules| check_origin(&request, rules));
        assert_eq!(code(result), row.code, "{}", row.note);
    }
    for row in &rows.own_pages {
        let own = "https://home.example.com";
        let result = check_own_page(&row.method, row.origin.as_deref(), own, row.form_token);
        assert_eq!(code(result), row.code, "{}", row.note);
    }
    for row in &rows.preflights {
        let request = PreflightRequest {
            method: &row.method,
            origin: row.origin.as_deref(),
            request_method: row.request_method.as_deref(),
            request_headers: row.request_headers.as_deref(),
        };
        let answered_by = party(row.answered_by.as_deref())?;
        let decision =
            rows.rules[&row.rules].with(|rules| answer_preflight(&request, rules, answered_by));
        match (row.kind.as_str(), decision) {
            ("none", Preflight::None) | ("forward", Preflight::Forward) => {}
            ("refuse", Preflight::Refuse(refusal)) => {
                assert_eq!(Some(refusal.code()), row.code.as_deref(), "{}", row.note);
            }
            ("allow", Preflight::Allow(headers)) => {
                let mut expected = reading(row.origin.as_deref().unwrap_or_default());
                let methods = row.allow_methods.clone().unwrap_or_default();
                expected.push(("Access-Control-Allow-Methods", methods));
                if let Some(names) = &row.allow_headers {
                    expected.push(("Access-Control-Allow-Headers", names.clone()));
                }
                let vary = "Origin, Access-Control-Request-Method, Access-Control-Request-Headers";
                expected.push(("Vary", vary.to_owned()));
                assert_eq!(headers, expected, "{}", row.note);
            }
            (_, decision) => return Err(format!("{}: {decision:?}", row.note).into()),
        }
    }
    for row in &rows.readable {
        let origin = row.origin.as_deref();
        let fields = rows.rules[&row.rules].with(|rules| readable_by(origin, rules));
        let mut expected = Vec::new();
        if row.allowed {
            expected = reading(origin.unwrap_or_default());
        }
        if row.vary {
            expected.push(("Vary", "Origin".to_owned()));
        }
        assert_eq!(fields, expected, "{}", row.note);
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Answer {
    note: String,
    fields: Fields,
    #[serde(default)]
    frameable: Vec<String>,
    resource_policy: Option<String>,
    added: Fields,
}

#[test]
fn answers_of_an_app() -> Result<(), Failure> {
    let rows: Vectors =
        serde_json::from_str(include_str!("../../../spec/app-route/vectors/origins.json"))?;
    for row in &rows.answers {
        let answered_by = party(row.answered_by.as_deref())?;
        let filter = |fields: &Fields| -> Result<Fields, Failure> {
            let origin = row.origin.as_deref();
            rows.rules[&row.rules].with(|rules| {
                readable_answer(fields, origin, rules, answered_by)
                    .into_iter()
                    .map(|(name, value)| Ok((name.into_owned(), String::from_utf8(value.into())?)))
                    .collect()
            })
        };
        let given = filter(&row.fields)?;
        assert_eq!(given, row.result, "{}", row.note);
        assert_eq!(filter(&given)?, given, "{}", row.note);
    }
    Ok(())
}

#[test]
fn answers() -> Result<(), Failure> {
    let rows: Vec<Answer> =
        serde_json::from_str(include_str!("../../../spec/app-route/vectors/answers.json"))?;
    assert_eq!(rows.len(), 8);
    for row in rows {
        let frameable: Vec<&str> = row.frameable.iter().map(String::as_str).collect();
        let resource_policy = match row.resource_policy.as_deref() {
            None => ResourcePolicy::SameOrigin,
            Some("cross-origin") => ResourcePolicy::CrossOrigin,
            Some(other) => return Err(format!("unknown policy {other}").into()),
        };
        let rules = AnswerRules {
            frameable: &frameable,
            resource_policy,
        };
        let added: Fields = protective_headers(&row.fields, &rules)
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value))
            .collect();
        assert_eq!(added, row.added, "{}", row.note);
    }
    Ok(())
}
