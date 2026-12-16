// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::{FieldRef, Filter, Kind, QueryError, Result, Scope, invalid, object, trim};
use serde_json::{Value, json};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

const BAD_DATE: &str = "VALIDATION_INVALID_DATE_RANGE";
const PRECISION: &str = "VALIDATION_MONEY_PRECISION";
const DEPTH: &str = "QUERY_FILTER_DEPTH_EXCEEDED";
const NESTING: &str = "QUERY_NESTING_LIMIT_EXCEEDED";
const OP: &str = "QUERY_UNSUPPORTED_OPERATOR";
const ALL: &[&str] = &[
    "eq", "ne", "in", "nin", "like", "ilike", "gt", "gte", "lt", "lte", "between", "isNull",
    "contains",
];

#[must_use]
pub fn operators(kind: Option<Kind>) -> &'static [&'static str] {
    match kind {
        Some(Kind::String) => &[
            "eq", "ne", "in", "nin", "like", "ilike", "isNull", "contains",
        ],
        Some(Kind::Number | Kind::Decimal | Kind::Date) => &[
            "eq", "ne", "in", "nin", "gt", "gte", "lt", "lte", "between", "isNull",
        ],
        Some(Kind::Json) => &["eq", "ne", "isNull", "contains"],
        _ => &["eq", "ne", "in", "nin", "isNull"],
    }
}

fn instant(text: &str) -> Result<i128> {
    let bad = || QueryError::new(BAD_DATE);
    if !text.is_ascii() {
        return Err(bad());
    }
    let normalized = if text.len() == 10 {
        format!("{text}T00:00:00Z")
    } else {
        if text.as_bytes().get(10) != Some(&b'T') {
            return Err(bad());
        }
        let (clock, zone) = if let Some(part) = text.strip_suffix('Z') {
            (part, "Z")
        } else {
            let (part, zone) = text
                .split_at_checked(text.len().checked_sub(6).ok_or_else(bad)?)
                .ok_or_else(bad)?;
            if !zone.starts_with(['+', '-']) {
                return Err(bad());
            }
            (part, zone)
        };
        match clock.len() {
            16 => format!("{clock}:00{zone}"),
            19..=23
                if clock.get(17..19) != Some("60")
                    && (clock.len() == 19
                        || (clock.len() >= 21 && clock.as_bytes()[19] == b'.')) =>
            {
                text.to_owned()
            }
            _ => return Err(bad()),
        }
    };
    OffsetDateTime::parse(&normalized, &Rfc3339)
        .map(|d| d.unix_timestamp_nanos())
        .map_err(|_| bad())
}

fn decimal(text: &str) -> bool {
    let number = text.strip_prefix('-').unwrap_or(text);
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    number
        .split_once('.')
        .map_or_else(|| digits(number), |(a, b)| digits(a) && digits(b))
}

fn scalar(value: &Value, kind: Option<Kind>) -> Result<Value> {
    if value.is_null() {
        return Err(invalid());
    }
    if kind == Some(Kind::Json) {
        return Ok(value.clone());
    }
    let text = match value {
        Value::Bool(v) => v.to_string(),
        Value::Number(v) => ryu_js::Buffer::new()
            .format_finite(v.as_f64().ok_or_else(invalid)?)
            .to_owned(),
        Value::String(v) => v.clone(),
        _ => return Err(invalid()),
    };
    let plain = trim(&text);
    match kind {
        Some(Kind::Number) => {
            let number = plain.parse::<f64>().map_err(|_| invalid())?;
            if !number.is_finite() {
                return Err(invalid());
            }
            if number.fract() == 0.0 && number.abs() <= 9_007_199_254_740_991.0 {
                Ok(json!(number as i64))
            } else {
                Ok(json!(number))
            }
        }
        Some(Kind::Decimal) => {
            if !decimal(plain)
                || value
                    .as_f64()
                    .is_some_and(|n| n.fract() != 0.0 || n.abs() > 9_007_199_254_740_991.0)
            {
                return Err(QueryError::new(PRECISION));
            }
            Ok(json!(plain))
        }
        Some(Kind::Boolean) => match plain.to_ascii_lowercase().as_str() {
            "true" => Ok(json!(true)),
            "false" => Ok(json!(false)),
            _ => Err(invalid()),
        },
        Some(Kind::Date) => {
            instant(plain)?;
            Ok(json!(plain))
        }
        None => Ok(value.clone()),
        _ => Ok(Value::String(text)),
    }
}

fn coerce(value: &Value, kind: Option<Kind>, op: &str) -> Result<Value> {
    if op == "isNull" {
        return match value {
            Value::Bool(_) => Ok(value.clone()),
            Value::String(s) if s.eq_ignore_ascii_case("true") => Ok(json!(true)),
            Value::String(s) if s.eq_ignore_ascii_case("false") => Ok(json!(false)),
            _ => Err(invalid()),
        };
    }
    if !matches!(op, "in" | "nin" | "between") {
        return scalar(value, kind);
    }
    let entries;
    let items = match value {
        Value::String(s) => {
            entries = s
                .split(',')
                .map(trim)
                .filter(|v| !v.is_empty())
                .map(|v| json!(v))
                .collect::<Vec<_>>();
            entries.as_slice()
        }
        Value::Array(values) => values.as_slice(),
        _ => std::slice::from_ref(value),
    };
    if items.is_empty() {
        return Err(QueryError::new("VALIDATION_INVALID_ENUM"));
    }
    if items.len() > 200 {
        return Err(QueryError::new(DEPTH));
    }
    if op == "between" && items.len() != 2 {
        return Err(if kind == Some(Kind::Date) {
            QueryError::new(BAD_DATE)
        } else {
            invalid()
        });
    }
    let bounds = items
        .iter()
        .map(|v| scalar(v, kind))
        .collect::<Result<Vec<_>>>()?;
    if op == "between"
        && kind == Some(Kind::Date)
        && instant(bounds[0].as_str().ok_or_else(invalid)?)?
            > instant(bounds[1].as_str().ok_or_else(invalid)?)?
    {
        return Err(QueryError::new(BAD_DATE));
    }
    Ok(Value::Array(bounds))
}

fn field(path: &str, scope: Scope<'_>) -> Result<(Option<Kind>, Option<FieldRef>)> {
    let declared = scope.schema.filterable.as_ref();
    if !declared.is_some_and(|names| names.iter().any(|name| name == path)) {
        if let Some((field, info)) = scope.dynamic(path).filter(|(_, info)| info.filterable) {
            return Ok((Some(info.kind), Some(field)));
        }
        if let Some(allowed) = declared {
            return Err(QueryError::denied("QUERY_UNKNOWN_FILTER_FIELD", allowed));
        }
    }
    Ok((scope.schema.kinds.get(path).copied(), None))
}

fn parse_map(value: &Value, scope: Scope<'_>, depth: usize) -> Result<Filter> {
    let map = value.as_object().ok_or_else(invalid)?;
    if map.values().filter(|v| !v.is_null()).count() > 32 {
        return Err(QueryError::new(NESTING));
    }
    let mut nodes = Vec::new();
    for (key, raw) in map {
        if raw.is_null() {
            continue;
        }
        if key == "$and" || key == "$or" {
            if depth >= 2 {
                return Err(QueryError::new(NESTING));
            }
            let values = raw
                .as_array()
                .map_or_else(|| std::slice::from_ref(raw), Vec::as_slice);
            if values.len() > 20 {
                return Err(QueryError::new(NESTING));
            }
            let children = values
                .iter()
                .map(|v| parse_map(v, scope, depth + 1))
                .collect::<Result<_>>()?;
            nodes.push(if key == "$and" {
                Filter::And { children }
            } else {
                Filter::Or { children }
            });
            continue;
        }
        if key.split('.').any(str::is_empty) {
            return Err(invalid());
        }
        if key.split('.').count() > 2 {
            return Err(QueryError::new(DEPTH));
        }
        let (kind, dynamic) = field(key, scope)?;
        let mut condition = |op: &str, v: &Value| -> Result<()> {
            let allowed = operators(kind);
            if !allowed.contains(&op) {
                let names = if ALL.contains(&op) { allowed } else { ALL };
                return Err(QueryError {
                    code: OP,
                    allowed: names.iter().map(|s| (*s).to_owned()).collect(),
                });
            }
            nodes.push(Filter::Condition {
                path: key.split('.').map(str::to_owned).collect(),
                op: op.to_owned(),
                value: coerce(v, kind, op)?,
                dynamic: dynamic.clone(),
            });
            Ok(())
        };
        if let Some(entries) = raw.as_object() {
            if entries.is_empty() {
                return Err(invalid());
            }
            for (op, v) in entries {
                if !v.is_null() {
                    condition(op, v)?;
                }
            }
        } else {
            condition(if raw.is_array() { "in" } else { "eq" }, raw)?;
        }
    }
    if nodes.len() == 1 {
        return nodes.pop().ok_or_else(invalid);
    }
    Ok(Filter::And { children: nodes })
}

pub fn parse_filter(raw: &Value, scope: Scope<'_>) -> Result<Option<Filter>> {
    if raw.is_null() || raw == "" {
        return Ok(None);
    }
    parse_map(object(raw)?.as_ref(), scope, 0).map(Some)
}
