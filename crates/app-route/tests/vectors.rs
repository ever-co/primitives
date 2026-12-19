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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HostCase {
    note: String,
    raw: String,
    host: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Paths {
    paths: Vec<PathCase>,
    return_paths: Vec<PathCase>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PathCase {
    #[serde(default)]
    note: String,
    raw: String,
    path: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Routes {
    public_paths: Vec<PublicPath>,
    rules: Rules,
    requests: Vec<Request>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PublicPath {
    path: String,
    valid: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Rules {
    public_routes: Vec<Route>,
    closed_paths: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Route {
    path: String,
    methods: Option<Vec<String>>,
    #[serde(default)]
    token_only: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Request {
    note: String,
    raw: String,
    method: String,
    kind: Option<String>,
    path: Option<String>,
    #[serde(default)]
    token_only: bool,
}

#[test]
fn hosts() -> Result<(), Failure> {
    let rows: Vec<HostCase> = vectors!("hosts.json")?;
    assert_eq!(rows.len(), 39);
    for row in rows {
        assert_eq!(normalize_host(&row.raw), row.host, "{}", row.note);
        if let Some(host) = row.host {
            assert_eq!(normalize_host(&host), Some(host));
        }
    }
    Ok(())
}

#[test]
fn paths() -> Result<(), Failure> {
    let rows: Paths = vectors!("paths.json")?;
    assert_eq!((rows.paths.len(), rows.return_paths.len()), (53, 20));
    for row in rows.paths {
        assert_eq!(normalize_path(&row.raw).ok(), row.path, "{}", row.note);
        if let Some(path) = row.path {
            assert_eq!(normalize_path(&path), Ok(path));
        }
    }
    for row in rows.return_paths {
        assert_eq!(normalize_return_path(&row.raw), row.path, "{}", row.raw);
    }
    assert_eq!(BadPath.to_string(), "bad_path");
    Ok(())
}

#[test]
fn routes() -> Result<(), Failure> {
    let rows: Routes = vectors!("routes.json")?;
    assert_eq!((rows.public_paths.len(), rows.requests.len()), (33, 51));
    for row in rows.public_paths {
        assert_eq!(is_public_route_path(&row.path), row.valid, "{}", row.path);
    }
    let methods: Vec<Option<Vec<&str>>> = rows
        .rules
        .public_routes
        .iter()
        .map(|route| Some(route.methods.as_ref()?.iter().map(String::as_str).collect()))
        .collect();
    let public: Vec<PublicRoute<'_>> = rows
        .rules
        .public_routes
        .iter()
        .zip(&methods)
        .map(|(route, methods)| PublicRoute {
            path: &route.path,
            methods: methods.as_deref(),
            token_only: route.token_only,
        })
        .collect();
    let closed: Vec<&str> = rows.rules.closed_paths.iter().map(String::as_str).collect();
    let rules = PathRules {
        public_routes: &public,
        closed_paths: &closed,
    };
    for row in rows.requests {
        let expected = match row.kind.as_deref() {
            None => None,
            Some("gateway") => Some(PathKind::Gateway),
            Some("closed") => Some(PathKind::Closed),
            Some("public") => Some(PathKind::Public),
            Some("private") => Some(PathKind::Private),
            Some(other) => return Err(format!("unknown kind {other}").into()),
        }
        .map(|kind| RouteDecision {
            path: row.path.clone().unwrap_or_default(),
            kind,
            token_only: row.token_only,
        });
        let decision = route_path(&row.raw, &row.method, &rules).ok();
        assert_eq!(decision, expected, "{}", row.note);
    }
    Ok(())
}
