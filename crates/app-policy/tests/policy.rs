// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

mod common;

use common::{Change, Failure, edited, knows};
use ever_app_policy::*;
use serde::Deserialize;
use serde_json::{Value, json};

fn example() -> Result<Value, Failure> {
    let source = include_str!("../../../spec/app-policy/vectors/example.json");
    Ok(serde_json::from_str(source)?)
}

fn policy_of(change: &Change) -> Result<Policy, Failure> {
    let document = check_policy(&edited(&example()?, change)?, None);
    Ok(Policy::new(
        document.map_err(|problem| format!("{problem:?}"))?,
    ))
}

#[test]
fn documents() -> Result<(), Failure> {
    #[derive(Deserialize)]
    struct Row {
        note: String,
        #[serde(flatten)]
        change: Change,
        known: Option<Vec<String>>,
        problem: Value,
    }
    #[derive(Deserialize)]
    struct Documents {
        rows: Vec<Row>,
    }
    let source = include_str!("../../../spec/app-policy/vectors/documents.json");
    let Documents { rows } = serde_json::from_str(source)?;
    assert_eq!(rows.len(), 295);
    let example = example()?;
    for row in rows {
        let document = edited(&example, &row.change)?;
        let known = row.known.as_deref().map(knows);
        let knows = known.as_ref().map(|knows| knows as KnowsBlock<'_>);
        let found = match check_policy(&document, knows) {
            Ok(read) => {
                // Nothing is lost between the text and the types.
                assert_eq!(serde_json::to_value(read)?, document, "{}", row.note);
                Value::Null
            }
            Err(problem) => json!({ "reason": problem.reason, "path": problem.path }),
        };
        assert_eq!(found, row.problem, "{}", row.note);
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Vectors {
    rights: Vec<Right>,
    peers: Vec<Peer>,
    read_only: Vec<ReadOnly>,
    ages: Vec<Age>,
    sign_in: Vec<SignInRow>,
}

#[derive(Deserialize)]
struct Right {
    note: String,
    host: String,
    caller: Caller,
    same_as: Option<Caller>,
    now: u64,
    #[serde(flatten)]
    change: Change,
    right: Value,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Caller {
    kind: String,
    id: Option<String>,
    source: Option<String>,
    verified_mail: Option<String>,
    #[serde(default)]
    stated_groups: Vec<String>,
}

impl Caller {
    fn read<'a>(&'a self, stated: &'a [&'a str]) -> Result<PolicyCaller<'a>, Failure> {
        let id = self.id.as_deref().ok_or("no id");
        Ok(match self.kind.as_str() {
            "nobody" => PolicyCaller::Nobody,
            "agent" => PolicyCaller::Agent(id?),
            "service" => PolicyCaller::Service(id?),
            _ => PolicyCaller::Person {
                id: id?,
                source: self.source.as_deref(),
                verified_mail: self.verified_mail.as_deref(),
                stated_groups: stated,
            },
        })
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Peer {
    note: String,
    host: String,
    caller: String,
    now: u64,
    #[serde(flatten)]
    change: Change,
    peer: Option<bool>,
    has_peer: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReadOnly {
    note: String,
    host: String,
    now: u64,
    #[serde(flatten)]
    change: Change,
    read_only: bool,
}

#[derive(Deserialize)]
struct Age {
    note: String,
    now: u64,
    #[serde(flatten)]
    change: Change,
    age: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SignInRow {
    note: String,
    #[serde(flatten)]
    change: Change,
    sign_in: Value,
}

fn vectors() -> Result<Vectors, Failure> {
    let source = include_str!("../../../spec/app-policy/vectors/rights.json");
    Ok(serde_json::from_str(source)?)
}

#[test]
fn rights() -> Result<(), Failure> {
    let rows = vectors()?.rights;
    assert_eq!(rows.len(), 85);
    for row in rows {
        let policy = policy_of(&row.change)?;
        let app = policy.app_at(&row.host).ok_or("no app")?;
        let stated: Vec<_> = row
            .caller
            .stated_groups
            .iter()
            .map(String::as_str)
            .collect();
        let found = policy.right_of(app, row.caller.read(&stated)?, row.now);
        if let Some(other) = &row.same_as {
            assert_eq!(policy.right_of(app, other.read(&[])?, row.now), found);
        }
        let found = found.map(
            |PolicyRight { roles, via_admins }| json!({ "roles": roles, "viaAdmins": via_admins }),
        );
        assert_eq!(found.unwrap_or_default(), row.right, "{}", row.note);
    }
    Ok(())
}

#[test]
fn sign_in() -> Result<(), Failure> {
    let rows = vectors()?.sign_in;
    assert_eq!(rows.len(), 6);
    for row in rows {
        let rules = policy_of(&row.change)?.sign_in();
        let found = json!({
            "home": rules.home,
            "app": rules.app,
            "admin": rules.admin,
            "fresh": rules.fresh,
            "secondFactor": rules.second_factor,
            "failClosed": rules.fail_closed,
        });
        assert_eq!(found, row.sign_in, "{}", row.note);
    }
    Ok(())
}

#[test]
fn calls_between_apps() -> Result<(), Failure> {
    let rows = vectors()?.peers;
    assert_eq!(rows.len(), 10);
    for row in rows {
        let policy = policy_of(&row.change)?;
        let app = policy.app_at(&row.host).ok_or("no app")?;
        let found = policy.peer(app, &row.caller, row.now);
        assert_eq!(found, row.peer, "{}", row.note);
        assert_eq!(policy.has_peer(app, row.now), row.has_peer, "{}", row.note);
    }
    Ok(())
}

#[test]
fn modes_and_ages() -> Result<(), Failure> {
    let Vectors {
        read_only, ages, ..
    } = vectors()?;
    assert_eq!((read_only.len(), ages.len()), (5, 12));
    for row in read_only {
        let policy = policy_of(&row.change)?;
        let app = policy.app_at(&row.host).ok_or("no app")?;
        let found = policy.is_read_only(app, row.now);
        assert_eq!(found, row.read_only, "{}", row.note);
    }
    for row in ages {
        let found = policy_of(&row.change)?.age(row.now);
        let found = format!("{found:?}").to_lowercase();
        assert_eq!(found, row.age, "{}", row.note);
    }
    Ok(())
}

#[test]
fn lookups() -> Result<(), Failure> {
    let policy = policy_of(&Change::default())?;
    for app in &policy.document().apps {
        assert_eq!(policy.app_at(&app.host), Some(app));
        assert_eq!(policy.app(&app.id, &app.environment), Some(app));
    }
    for person in &policy.document().people {
        assert_eq!(policy.person(&person.id), Some(person));
    }
    assert_eq!(policy.app_at("Notes.example.com"), None);
    assert_eq!(policy.app("app_site", "preview-7"), None);
    assert_eq!(policy.person(""), None);
    Ok(())
}
