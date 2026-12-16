// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::{Direction, QueryError, Result, Schema, Scope, SortKey, invalid, trim};
use serde_json::Value;

const LIMIT: usize = 3;
const DEPTH: usize = 4;
const DENIED: &str = "QUERY_SORT_NOT_ALLOWED";

fn token(raw: &str) -> Result<Option<SortKey>> {
    let text = trim(raw);
    if text.is_empty() {
        return Ok(None);
    }
    let (field, direction) = if let Some(name) = text.strip_prefix('-') {
        (name, Direction::Desc)
    } else {
        (text.strip_prefix('+').unwrap_or(text), Direction::Asc)
    };
    if field.is_empty() || field.starts_with(['-', '+']) {
        return Err(invalid());
    }
    Ok(Some(SortKey {
        field: field.to_owned(),
        direction,
        dynamic: None,
    }))
}

fn tokens(value: &Value, depth: usize, keys: &mut Vec<SortKey>) -> Result<()> {
    if value.is_null() || value == "" {
        return Ok(());
    }
    if depth > DEPTH {
        return Err(invalid());
    }
    match value {
        Value::Array(values) => {
            for v in values {
                tokens(v, depth + 1, keys)?;
            }
        }
        Value::String(s) => {
            for part in s.split(',') {
                keys.extend(token(part)?);
            }
        }
        Value::Object(map) if map.get("field").is_some_and(Value::is_string) => {
            let field = trim(value["field"].as_str().ok_or_else(invalid)?);
            if field.is_empty() || field.starts_with(['-', '+']) || field.contains(',') {
                return Err(invalid());
            }
            let direction = match &value["direction"] {
                Value::Null => Direction::Asc,
                Value::String(s) if s.eq_ignore_ascii_case("ASC") => Direction::Asc,
                Value::String(s) if s.eq_ignore_ascii_case("DESC") => Direction::Desc,
                _ => return Err(invalid()),
            };
            keys.push(SortKey {
                field: field.to_owned(),
                direction,
                dynamic: None,
            });
        }
        Value::Object(map) if depth == 0 => {
            let mut rows = Vec::new();
            for (key, value) in map {
                let name = value.as_str().ok_or_else(invalid)?;
                if key.is_empty() || !key.bytes().all(|b| b.is_ascii_digit()) || name.contains(',')
                {
                    return Err(invalid());
                }
                rows.push((key.parse::<f64>().map_err(|_| invalid())?, name));
            }
            rows.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (_, name) in rows {
                keys.extend(token(name)?);
            }
        }
        _ => return Err(invalid()),
    }
    Ok(())
}

pub fn parse_sort(raw: &Value, scope: Scope<'_>) -> Result<Vec<SortKey>> {
    let mut keys = Vec::new();
    tokens(raw, 0, &mut keys)?;
    if keys.len() > LIMIT {
        return Err(QueryError::new(DENIED));
    }
    let list = scope.schema.sortable.as_ref();
    for key in &mut keys {
        if list.is_some_and(|v| v.contains(&key.field)) {
            continue;
        }
        if let Some((field, _)) = scope.dynamic(&key.field).filter(|(_, info)| info.sortable) {
            key.dynamic = Some(field);
        } else if let Some(allowed) = list {
            return Err(QueryError::denied(DENIED, allowed));
        }
    }
    Ok(keys)
}

pub(crate) fn defaults(schema: &Schema) -> Result<Vec<SortKey>> {
    let mut keys = Vec::new();
    for text in schema.default_sort.iter().flatten() {
        for part in text.split(',') {
            keys.extend(token(part)?);
        }
    }
    if keys.len() > LIMIT {
        return Err(QueryError::new(DENIED));
    }
    Ok(keys)
}

#[must_use]
pub fn format_sort_keys(sort: &[SortKey]) -> String {
    sort.iter()
        .map(|key| {
            if key.direction == Direction::Desc {
                format!("-{}", key.field)
            } else {
                key.field.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

pub fn parse_legacy_order(raw: &Value, schema: &Schema) -> Result<Vec<SortKey>> {
    fn walk(raw: &Value, schema: &Schema, depth: usize, out: &mut Vec<SortKey>) -> Result<()> {
        if let Some(items) = raw.as_array() {
            if depth >= DEPTH {
                return Err(invalid());
            }
            for item in items {
                walk(item, schema, depth + 1, out)?;
            }
        } else if let Some(map) = raw.as_object() {
            for (field, d) in map {
                if out.len() >= LIMIT {
                    break;
                }
                if d.is_array()
                    || d.is_object()
                    || schema.sortable.as_ref().is_some_and(|v| !v.contains(field))
                {
                    continue;
                }
                let text = trim(d.as_str().unwrap_or_default()).to_ascii_uppercase();
                let direction = if text.starts_with("DESC")
                    || text.starts_with('-')
                    || d.as_f64().is_some_and(|n| n < 0.)
                {
                    Direction::Desc
                } else {
                    Direction::Asc
                };
                out.push(SortKey {
                    field: field.clone(),
                    direction,
                    dynamic: None,
                });
            }
        }
        Ok(())
    }
    let mut keys = Vec::new();
    walk(raw, schema, 0, &mut keys)?;
    Ok(keys)
}
