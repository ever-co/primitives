// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::{FieldSelection, QueryError, Result, Schema, invalid, trim};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashSet};

const FIELD: &str = "QUERY_FIELD_NOT_SELECTABLE";
const DEPTH: &str = "QUERY_EXPAND_DEPTH_EXCEEDED";

fn list(value: &Value, depth: usize, out: &mut Vec<String>) -> Result<()> {
    match value {
        Value::Null => (),
        Value::String(s) => out.extend(
            s.split(',')
                .map(trim)
                .filter(|v| !v.is_empty())
                .map(str::to_owned),
        ),
        Value::Array(values) if depth < 4 => {
            for v in values {
                list(v, depth + 1, out)?;
            }
        }
        _ => return Err(invalid()),
    }
    Ok(())
}

fn check(path: &str, segments: usize, code: &'static str) -> Result<()> {
    if path.split('.').any(str::is_empty) {
        return Err(invalid());
    }
    if path.split('.').count() > segments {
        return Err(QueryError::new(code));
    }
    Ok(())
}

fn mask(map: &Map<String, Value>, prefix: &str, out: &mut Vec<String>) -> Result<()> {
    for (name, value) in map {
        if name.is_empty() {
            return Err(invalid());
        }
        let path = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}.{name}")
        };
        if let Some(inner) = value.as_object() {
            check(&path, 2, FIELD)?;
            mask(inner, &path, out)?;
        } else if !(value.is_null() || value == false || value == "" || value.as_f64() == Some(0.0))
        {
            out.push(path);
        }
    }
    Ok(())
}

fn checked(
    mut paths: Vec<String>,
    allowed: Option<&[String]>,
    expand: bool,
) -> Result<Vec<String>> {
    let (width, segments, code) = if expand {
        (5, 3, DEPTH)
    } else {
        (60, 2, FIELD)
    };
    if paths.len() > width {
        return Err(QueryError::new(code));
    }
    for path in &paths {
        check(path, segments, code)?;
    }
    if let Some(names) = allowed
        && paths.iter().any(|path| !names.contains(path))
    {
        return Err(QueryError::denied(
            if expand {
                "QUERY_EXPAND_NOT_ALLOWED"
            } else {
                FIELD
            },
            names,
        ));
    }
    let mut seen = HashSet::new();
    paths.retain(|p| seen.insert(p.clone()));
    Ok(paths)
}

pub fn parse_fields(raw: &Value, schema: &Schema) -> Result<Option<FieldSelection>> {
    let mut paths = Vec::new();
    if let Some(map) = raw.as_object() {
        mask(map, "", &mut paths)?;
    } else {
        list(raw, 0, &mut paths)?;
    }
    let paths = checked(paths, schema.selectable.as_deref(), false)?;
    Ok((!paths.is_empty()).then_some(FieldSelection { paths }))
}

pub fn parse_expand(raw: &Value, schema: &Schema) -> Result<Vec<String>> {
    let mut paths = Vec::new();
    list(raw, 0, &mut paths)?;
    checked(paths, schema.expandable.as_deref(), true)
}

#[derive(Default)]
struct Projection<'a> {
    whole: bool,
    children: BTreeMap<&'a str, Projection<'a>>,
}

impl Projection<'_> {
    fn project(&self, value: &Value) -> Option<Value> {
        if self.whole || value.is_null() {
            return Some(value.clone());
        }
        if let Some(items) = value.as_array() {
            return Some(Value::Array(
                items
                    .iter()
                    .map(|item| {
                        if item.is_array() {
                            Value::Null
                        } else {
                            self.project(item).unwrap_or_default()
                        }
                    })
                    .collect(),
            ));
        }
        let source = value.as_object()?;
        let mut out = Map::new();
        for (key, node) in &self.children {
            if let Some(child) = source.get(*key).and_then(|v| node.project(v)) {
                out.insert((*key).to_owned(), child);
            }
        }
        Some(Value::Object(out))
    }
}

pub fn apply_projection(rows: &[Value], selection: Option<&FieldSelection>) -> Result<Vec<Value>> {
    let Some(mask) = selection.filter(|v| !v.paths.is_empty()) else {
        return Ok(rows.to_vec());
    };
    let mut tree = Projection::default();
    for path in &mask.paths {
        if path.split('.').any(|p| p.is_empty() || p == "__proto__") {
            continue;
        }
        if path.split('.').count() > 32 {
            return Err(QueryError::new(FIELD));
        }
        let mut node = &mut tree;
        for key in path.split('.') {
            node = node.children.entry(key).or_default();
        }
        node.whole = true;
    }
    rows.iter()
        .map(|row| tree.project(row).ok_or_else(invalid))
        .collect()
}
