// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#[expect(dead_code, reason = "other tests use the rest")]
mod common;

use common::{Change, Failure, edited};
use ever_app_policy::{
    LocalChange, PolicyApp, PolicyDocument, PolicyTaken, TakeOptions, Widening, check_policy,
    take_policy, write_policy,
};
use serde::Deserialize;
use serde_json::{Map, Value};

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct WideningRow {
    note: String,
    in_force: Change,
    former: Option<Change>,
    set: Map<String, Value>,
    remove: Vec<String>,
    opens: Vec<Widening>,
    held: Change,
    left: Vec<String>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct LocalRow {
    note: String,
    in_force: Option<Change>,
    set: Map<String, Value>,
    remove: Vec<String>,
    changes: Vec<LocalChange>,
    hold: bool,
    accepted: Vec<Widening>,
    document: Change,
    opened: Vec<Widening>,
    waiting: Vec<Widening>,
    local_changes_unknown: bool,
}

#[derive(Deserialize)]
struct Vectors {
    changes: Vec<LocalChange>,
    widening: Vec<WideningRow>,
    local: Vec<LocalRow>,
}

fn vectors() -> Result<(Value, Vectors), Failure> {
    let example = include_str!("../../../spec/app-policy/vectors/example.json");
    let vectors = include_str!("../../../spec/app-policy/vectors/take.json");
    Ok((
        serde_json::from_str(example)?,
        serde_json::from_str(vectors)?,
    ))
}

fn read(document: &Value) -> Result<PolicyDocument, Failure> {
    check_policy(document, None).map_err(|problem| format!("{problem:?}").into())
}

/// A gateway stores the document and reads it again after a restart.
fn expect_to_last(document: &PolicyDocument) -> Result<(), Failure> {
    let written = write_policy(document, None, None).map_err(|refusal| format!("{refusal:?}"))?;
    let bytes: Vec<u8> = written
        .parts
        .into_iter()
        .flat_map(|part| part.bytes)
        .collect();
    assert_eq!(&read(&serde_json::from_slice(&bytes)?)?, document);
    Ok(())
}

#[test]
fn widening() -> Result<(), Failure> {
    let (
        example,
        Vectors {
            changes, widening, ..
        },
    ) = vectors()?;
    assert_eq!(widening.len(), 180);
    for row in widening {
        let note = &row.note;
        let (set, remove) = (row.set, row.remove);
        let new = edited(&example, &Change { set, remove })?;
        let before = edited(&example, &row.in_force)?;
        let held = read(&edited(&new, &row.held)?)?;
        let (next, in_force) = (read(&new)?, read(&before)?);
        let former = row.former.map(|change| read(&edited(&example, &change)?));
        let former = former
            .transpose()?
            .map_or_else(Vec::new, |document| document.apps);
        let left = row.left.iter().map(|path| {
            let app = before.pointer(path).ok_or("no such app")?;
            Ok(serde_json::from_value(app.clone())?)
        });
        let left = left.collect::<Result<Vec<PolicyApp>, Failure>>()?;
        let (waiting, at_once): (Vec<_>, Vec<_>) =
            row.opens.iter().cloned().partition(|one| one.can_wait);

        let open = TakeOptions {
            in_force: Some(&in_force),
            former: &former,
            changes: &changes,
            ..TakeOptions::default()
        };
        let hold = TakeOptions { hold: true, ..open };
        let all = PolicyTaken {
            document: next.clone(),
            opened: row.opens.clone(),
            waiting: Vec::new(),
            former: left.clone(),
            local_changes_unknown: false,
        };
        assert_eq!(take_policy(&next, &open), all, "{note}");
        let accepted = TakeOptions {
            accepted: &row.opens,
            ..hold
        };
        assert_eq!(take_policy(&next, &accepted), all, "{note}");
        let mut part = PolicyTaken {
            document: held.clone(),
            opened: at_once,
            waiting,
            ..all.clone()
        };
        assert_eq!(take_policy(&next, &hold), part, "{note}");

        // The same document again: what waits still waits, and nothing is said twice.
        (part.opened, part.former) = (Vec::new(), Vec::new());
        let later = [former.clone(), left].concat();
        let hold = TakeOptions {
            former: &later,
            ..hold
        };
        let again = TakeOptions {
            in_force: Some(&held),
            ..hold
        };
        assert_eq!(take_policy(&next, &again), part, "{note}");
        let mut rest = PolicyTaken {
            opened: part.waiting,
            former: Vec::new(),
            ..all
        };
        let again = TakeOptions {
            in_force: Some(&held),
            hold: false,
            ..hold
        };
        assert_eq!(take_policy(&next, &again), rest, "{note}");
        rest.opened = Vec::new();
        let again = TakeOptions {
            in_force: Some(&next),
            ..hold
        };
        assert_eq!(take_policy(&next, &again), rest, "{note}");
        expect_to_last(&held)?;
    }
    Ok(())
}

#[test]
fn changes_at_the_gateway() -> Result<(), Failure> {
    let (example, Vectors { local, .. }) = vectors()?;
    assert_eq!(local.len(), 40);
    for row in local {
        let note = &row.note;
        let (set, remove) = (row.set, row.remove);
        let new = edited(&example, &Change { set, remove })?;
        let next = read(&new)?;
        let before = row.in_force.map(|change| read(&edited(&example, &change)?));
        let before = before.transpose()?;
        let result = PolicyTaken {
            document: read(&edited(&new, &row.document)?)?,
            opened: row.opened,
            waiting: row.waiting,
            former: Vec::new(),
            local_changes_unknown: row.local_changes_unknown,
        };
        let options = TakeOptions {
            in_force: before.as_ref(),
            former: &[],
            changes: &row.changes,
            hold: row.hold,
            accepted: &row.accepted,
        };
        assert_eq!(take_policy(&next, &options), result, "{note}");
        let again = TakeOptions {
            in_force: Some(&result.document),
            hold: true,
            ..options
        };
        let again = take_policy(&next, &again);
        assert_eq!(again.document, result.document, "{note}");
        expect_to_last(&result.document)?;
    }
    Ok(())
}

/// Consumers send these to a page, so the names are part of the interface.
#[test]
fn names() -> Result<(), Failure> {
    let vectors = include_str!("../../../spec/app-policy/vectors/take.json");
    let Value::Object(vectors) = serde_json::from_str(vectors)? else {
        return Err("no block".into());
    };
    for rows in [vectors.get("widening"), vectors.get("local")] {
        for row in rows.and_then(Value::as_array).into_iter().flatten() {
            for field in ["opens", "opened", "waiting", "accepted"] {
                let Some(entries) = row.get(field) else {
                    continue;
                };
                let read: Vec<Widening> = serde_json::from_value(entries.clone())?;
                assert_eq!(&serde_json::to_value(read)?, entries);
            }
        }
    }
    Ok(())
}
