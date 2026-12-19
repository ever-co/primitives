// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_app_spec::{
    AppIssueCode, AppPlace, Right, RightChange, RightLine, compare_rights, hash_rights, issue_of,
    keep_rights, preview_rights, rights_of,
};
use serde::Deserialize;
use serde_json::{Value, json};

type Failure = Box<dyn std::error::Error>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Place {
    target: Option<String>,
    environment: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    note: String,
    spec: Value,
    place: Option<Place>,
    rights: Vec<Right>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    change: RightChange,
    right: Right,
    #[serde(default)]
    before: Vec<Right>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lines {
    note: String,
    given: Option<Vec<Right>>,
    wanted: Vec<Right>,
    lines: Vec<Line>,
    kept: Vec<Right>,
    full: Option<Vec<Right>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Answer {
    note: String,
    given: Option<Vec<Right>>,
    wanted: Vec<Right>,
    accepted: Vec<Right>,
    kept: Vec<Right>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Hash {
    note: String,
    rights: Vec<Right>,
    hash: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Preview {
    rights: Vec<Right>,
    preview: Vec<Right>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Sentence {
    right: Right,
    text: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Issue {
    issue: Value,
    text: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Vectors {
    documents: Vec<Document>,
    lines: Vec<Lines>,
    answers: Vec<Answer>,
    hashes: Vec<Hash>,
    previews: Vec<Preview>,
    sentences: Vec<Sentence>,
    issues: Vec<Issue>,
}

fn vectors() -> Result<Vectors, Failure> {
    let source = include_str!("../../../spec/app-spec/vectors/rights.json");
    Ok(serde_json::from_str(source)?)
}

fn rights_in(lines: &[RightLine]) -> Vec<Right> {
    lines.iter().map(|line| line.right.clone()).collect()
}

fn needs_person(mut lines: Vec<RightLine>) -> Vec<Right> {
    lines.retain(|line| matches!(line.change, RightChange::Added | RightChange::Wider));
    rights_in(&lines)
}

fn backwards(rights: &[Right]) -> Vec<Right> {
    rights.iter().rev().cloned().collect()
}

#[test]
fn rights_of_a_document() -> Result<(), Failure> {
    let rows = vectors()?.documents;
    assert_eq!(rows.len(), 41);
    for row in rows {
        let document = json!({"apiVersion": "works.ever.co/v1", "kind": "Work", "spec": row.spec});
        let place = row.place.as_ref();
        let place = AppPlace {
            target: place.and_then(|place| place.target.as_deref()),
            environment: place.and_then(|place| place.environment.as_deref()),
        };
        assert_eq!(rights_of(&document, place), row.rights, "{}", row.note);
    }
    Ok(())
}

#[test]
fn two_lists_of_rights() -> Result<(), Failure> {
    let rows = vectors()?.lines;
    assert_eq!(rows.len(), 90);
    for row in rows {
        let (note, wanted, kept) = (&row.note, &row.wanted, &row.kept);
        let given = row.given.as_deref();
        let full = row.full.as_ref().unwrap_or(wanted);
        let found = compare_rights(given, wanted);
        let lines = row.lines.into_iter().map(|line| RightLine {
            change: line.change,
            sentence: line.right.to_string(),
            right: line.right,
            before: line.before,
        });
        assert_eq!(found, lines.collect::<Vec<RightLine>>(), "{note}");
        // Neither the order nor an entry that stands twice changes anything.
        let other = given.map(backwards);
        let twice = [backwards(wanted), backwards(wanted)].concat();
        assert_eq!(compare_rights(other.as_deref(), &twice), found, "{note}");
        let all = rights_in(&found);
        let asked = needs_person(found);
        assert_eq!(keep_rights(given, wanted, &[]), *kept, "{note}");
        assert_eq!(keep_rights(given, wanted, &all), *full, "{note}");
        // The same document again: the same rights need a person, and nothing else changes.
        let again = compare_rights(Some(kept), wanted);
        assert_eq!(needs_person(again), asked, "{note}");
        assert_eq!(keep_rights(Some(kept), wanted, &[]), *kept, "{note}");
        assert_eq!(keep_rights(Some(kept), wanted, &all), *full, "{note}");
        assert!(needs_person(compare_rights(Some(full), wanted)).is_empty());
        // A yes to a right with another reason gives nothing.
        let other = asked.into_iter().map(|right| Right {
            purposes: vec!["other words".to_owned()],
            ..right
        });
        let other: Vec<Right> = other.collect();
        assert_eq!(keep_rights(given, wanted, &other), *kept, "{note}");
    }
    Ok(())
}

#[test]
fn a_yes_to_some_lines() -> Result<(), Failure> {
    let rows = vectors()?.answers;
    assert_eq!(rows.len(), 7);
    for row in rows {
        let (wanted, kept) = (&row.wanted, &row.kept);
        let later = keep_rights(row.given.as_deref(), wanted, &row.accepted);
        assert_eq!(later, *kept, "{}", row.note);
        let again = keep_rights(Some(kept), wanted, &row.accepted);
        assert_eq!(again, *kept, "{}", row.note);
        assert_eq!(keep_rights(Some(kept), wanted, &[]), *kept);
    }
    Ok(())
}

#[test]
fn hashes_previews_and_sentences() -> Result<(), Failure> {
    let vectors = vectors()?;
    assert_eq!(vectors.hashes.len(), 5);
    for row in vectors.hashes {
        assert_eq!(hash_rights(&row.rights), row.hash, "{}", row.note);
        assert_eq!(hash_rights(&backwards(&row.rights)), row.hash);
    }
    assert_eq!(vectors.previews.len(), 1);
    for row in vectors.previews {
        assert_eq!(preview_rights(&row.rights), row.preview);
    }
    assert_eq!(vectors.sentences.len(), 19);
    for row in vectors.sentences {
        assert_eq!(row.right.to_string(), row.text);
    }
    let codes = [
        AppIssueCode::RightsWaiting,
        AppIssueCode::PreviewRightsWithheld,
    ];
    assert_eq!(vectors.issues.len(), codes.len());
    for (row, code) in vectors.issues.into_iter().zip(codes) {
        let issue = issue_of(code, "/spec", []);
        assert_eq!(serde_json::to_value(&issue)?, row.issue);
        assert_eq!(issue.to_string(), row.text);
    }
    Ok(())
}

#[test]
fn the_table_of_rights_is_data() -> Result<(), Failure> {
    let source = include_str!("../../../spec/app-spec/rights.json");
    assert_eq!(include_str!("../src/rights.json"), source);
    // The order of the table is the order of the kinds.
    let table: Vec<Value> = serde_json::from_str(source)?;
    let kinds = table.iter().map(|row| {
        let right: Right = serde_json::from_value(json!({"kind": row["kind"]}))?;
        Ok(right.kind)
    });
    let kinds = kinds.collect::<Result<Vec<_>, Failure>>()?;
    assert!(kinds.is_sorted_by(|left, right| left < right));
    assert_eq!(kinds.len(), 21);
    Ok(())
}
