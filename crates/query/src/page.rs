// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::{Direction, Page, QueryError, Result, Schema, SortKey, invalid, object, trim};
use serde_json::Value;

const LIMIT: &str = "QUERY_PAGE_LIMIT_EXCEEDED";
const CURSOR: &str = "QUERY_CURSOR_INVALID";
const SAFE: i64 = 9_007_199_254_740_991;

fn integer(raw: &Value) -> Result<Option<i64>> {
    if raw.is_null() || raw == "" {
        return Ok(None);
    }
    let number = match raw {
        Value::String(s) => trim(s).parse::<i64>().map_err(|_| invalid())?,
        Value::Number(n) => {
            let f = n.as_f64().ok_or_else(invalid)?;
            if f.fract() != 0.0 {
                return Err(invalid());
            }
            f as i64
        }
        _ => return Err(invalid()),
    };
    if !(-SAFE..=SAFE).contains(&number) {
        return Err(invalid());
    }
    Ok(Some(number))
}

fn cursor(value: &Value) -> Result<Option<&str>> {
    if value.is_null() || value == "" {
        return Ok(None);
    }
    value
        .as_str()
        .map(Some)
        .ok_or_else(|| QueryError::new(CURSOR))
}

pub fn parse_page(raw: &Value, schema: &Schema, sort: &[SortKey]) -> Result<Page> {
    let empty = serde_json::json!({});
    let data = if raw.is_null() || raw == "" {
        &empty
    } else {
        raw
    };
    let page = object(data)?;
    let cap = schema
        .max_page_size
        .filter(|v| *v > 0)
        .unwrap_or(100)
        .min(100);
    let default = schema
        .default_page_size
        .filter(|v| *v > 0)
        .unwrap_or(20)
        .min(cap);
    let size = integer(&page["limit"])?.unwrap_or(i64::from(default));
    if size > i64::from(cap) {
        return Err(QueryError::new(LIMIT));
    }
    if size < 1 {
        return Err(invalid());
    }
    let limit = size as u16;
    let after = cursor(&page["after"])?;
    let before = cursor(&page["before"])?;
    let number = integer(&page["number"])?;
    if let Some(token) = after.or(before) {
        if (after.is_some() && before.is_some()) || number.is_some() {
            return Err(QueryError::new(LIMIT));
        }
        if schema.default_sort.as_ref().is_none_or(Vec::is_empty) {
            return Err(QueryError::new(CURSOR));
        }
        let order: Vec<_> = sort
            .iter()
            .map(|key| ever_pagination::SortKey {
                field: key.field.clone(),
                direction: match key.direction {
                    Direction::Asc => ever_pagination::Direction::Asc,
                    Direction::Desc => ever_pagination::Direction::Desc,
                },
            })
            .collect();
        ever_pagination::decode_for_sort(token, &order).map_err(|e| QueryError::new(e.code()))?;
        return Ok(Page::Cursor {
            limit,
            after: after.map(str::to_owned),
            before: before.map(str::to_owned),
        });
    }
    let n = number.unwrap_or(1);
    if n < 1 {
        return Err(invalid());
    }
    if n > 1000 {
        return Err(QueryError::new(LIMIT));
    }
    Ok(Page::Offset {
        number: n as u16,
        limit,
    })
}

pub fn page_number_from_offset(offset: &Value, limit: u32) -> Result<u16> {
    let size = if limit == 0 { 20 } else { limit };
    let n = integer(offset)?.unwrap_or(0).max(0) / i64::from(size) + 1;
    if n > 1000 {
        return Err(QueryError::new(LIMIT));
    }
    Ok(n as u16)
}

pub fn parse_search(raw: &Value) -> Result<Option<String>> {
    if raw.is_null() {
        return Ok(None);
    }
    let text = trim(raw.as_str().ok_or_else(invalid)?);
    if text.encode_utf16().count() > 128 {
        return Err(invalid());
    }
    Ok((!text.is_empty()).then(|| text.to_owned()))
}
