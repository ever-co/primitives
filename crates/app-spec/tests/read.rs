// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_app_spec::{AppNeedKind, AppPlace, AppSqlEngine, read_document, resolve_document};
use serde::Deserialize;
use serde_json::{Map, Value, json};

type Failure = Box<dyn std::error::Error>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    note: String,
    document: Value,
    read: Value,
}

/// The document without the notes of its author, with one form for each number. The number 404 is the word
/// with these digits.
fn plain(value: &Value) -> Value {
    match value {
        Value::Object(fields) => {
            let fields = fields.iter().filter(|(key, _)| !key.starts_with("x-"));
            let fields = fields.map(|(key, value)| (key.clone(), plain(value)));
            Value::Object(fields.collect::<Map<String, Value>>())
        }
        Value::Array(entries) => entries.iter().map(plain).collect(),
        Value::Number(number) if number.as_u64() == Some(404) => json!("404"),
        Value::Number(number) => json!(number.as_f64()),
        other => other.clone(),
    }
}

fn read(document: &Value) -> Result<Value, Failure> {
    Ok(plain(&serde_json::to_value(read_document(document))?))
}

#[test]
fn examples() -> Result<(), Failure> {
    let source = include_str!("../../../spec/app-spec/vectors/read.json");
    let rows: Vec<Row> = serde_json::from_str(source)?;
    assert_eq!(rows.len(), 19);
    for row in rows {
        assert_eq!(read(&row.document)?, plain(&row.read), "{}", row.note);
    }
    Ok(())
}

#[test]
fn a_correct_document_keeps_everything_but_its_notes() -> Result<(), Failure> {
    let source = include_str!("../../../spec/app-spec/vectors/documents.json");
    let source: Value = serde_json::from_str(source)?;
    let documents = source["documents"].as_object().ok_or("no documents")?;
    assert_eq!(documents.len(), 4);
    for (name, document) in documents {
        let document = json!({ "spec": document["spec"] });
        assert_eq!(read(&document)?, plain(&document), "{name}");
    }
    Ok(())
}

#[test]
fn what_stands_at_a_place_can_be_read_too() -> Result<(), Failure> {
    let source = include_str!("../../../spec/app-spec/vectors/places.json");
    let source: Value = serde_json::from_str(source)?;
    let rows = source["resolved"].as_array().ok_or("no list")?;
    let mut count = 0;
    for row in rows
        .iter()
        .filter(|row| read_document(&row["document"]).is_some())
    {
        let place = AppPlace {
            target: row["place"]["target"].as_str(),
            environment: row["place"]["environment"].as_str(),
        };
        let resolved = resolve_document(&row["document"], place);
        assert!(
            read_document(&resolved.document).is_some(),
            "{}",
            row["note"]
        );
        count += 1;
    }
    assert!(count > 5);
    Ok(())
}

#[test]
fn a_need_by_its_type() -> Result<(), Failure> {
    let need = json!({ "name": "db", "type": "sql", "engines": ["sqlite", "postgres"] });
    let document = json!({ "spec": { "appSpecVersion": 2, "needs": [need] } });
    let document = read_document(&document).ok_or("cannot be read")?;
    let needs = document.spec.needs.unwrap_or_default();
    let need = needs.first().ok_or("no need")?;
    assert_eq!(need.name, "db");
    let AppNeedKind::Sql(sql) = &need.kind else {
        return Err("another type".into());
    };
    assert_eq!(sql.engines, [AppSqlEngine::Sqlite, AppSqlEngine::Postgres]);
    Ok(())
}
