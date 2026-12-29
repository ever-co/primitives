// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::{QueryError, Result, invalid};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::Serialize;
use serde_json::Value;

const SAFE: u64 = 9_007_199_254_740_991;
const DEFAULT_SIZE: u64 = 20;
const MAX_SIZE: u64 = 100;
const MAX_PAGE: u64 = 1000;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct ConnectionWindow {
    pub skip: u64,
    pub take: u64,
}

#[derive(Debug, Serialize)]
pub struct OffsetEdge<'a, T> {
    pub node: &'a T,
    pub cursor: String,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OffsetPageInfo {
    pub has_next_page: bool,
    pub has_previous_page: bool,
    pub start_cursor: Option<String>,
    pub end_cursor: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OffsetConnection<'a, T> {
    pub nodes: &'a [T],
    pub edges: Vec<OffsetEdge<'a, T>>,
    pub total_count: u64,
    pub page_info: OffsetPageInfo,
}

/// Encode a zero-based position in the portable integer range.
pub fn encode_offset_cursor(offset: u64) -> Result<String> {
    if offset > SAFE {
        return Err(invalid());
    }
    Ok(STANDARD.encode(offset.to_string()))
}

fn bad_cursor() -> QueryError {
    QueryError::new("PAGINATION_CURSOR_INVALID")
}

/// Accept only the canonical padded encoding of an unsigned decimal integer.
pub fn read_cursor_offset(cursor: &str) -> Result<u64> {
    if cursor.is_empty() || cursor.len() > 24 {
        return Err(bad_cursor());
    }
    let bytes = STANDARD.decode(cursor).map_err(|_| bad_cursor())?;
    let text = std::str::from_utf8(&bytes).map_err(|_| bad_cursor())?;
    let value = text.parse::<u64>().map_err(|_| bad_cursor())?;
    if value > SAFE || value.to_string() != text {
        return Err(bad_cursor());
    }
    Ok(value)
}

fn anchor(input: &Value) -> Result<u64> {
    read_cursor_offset(input.as_str().ok_or_else(bad_cursor)?)
}

/// Decode an exclusive cursor window or an offset request. Null members are absent.
pub fn resolve_connection_window(input: &Value) -> Result<ConnectionWindow> {
    if !(input.is_object() || input.is_null()) {
        return Err(invalid());
    }
    let field = |key: &str| input.get(key).filter(|v| !v.is_null());
    let (first, last) = (field("first"), field("last"));
    let (after, before) = (field("after"), field("before"));
    let (limit, offset) = (field("limit"), field("offset"));
    if first.is_some() && last.is_some() || after.is_some() && before.is_some() {
        return Err(QueryError::new("PAGINATION_DIRECTION_CONFLICT"));
    }
    if last.is_some() && before.is_none() {
        return Err(QueryError::new("PAGINATION_ANCHOR_REQUIRED"));
    }
    if first.or(last).or(after).or(before).is_some() && limit.or(offset).is_some() {
        return Err(QueryError::new("PAGINATION_STYLE_CONFLICT"));
    }

    let number = |n: &Value| n.as_f64().map(f64::trunc).ok_or_else(invalid);
    let requested = first
        .or(last)
        .or(limit)
        .map(number)
        .transpose()?
        .unwrap_or_default();
    let width = if requested == 0.0 {
        DEFAULT_SIZE
    } else {
        (requested as u64).clamp(1, MAX_SIZE)
    };
    let (skip, take) = if let Some(cursor) = after {
        (anchor(cursor)? + 1, width)
    } else if let Some(cursor) = before {
        let end = anchor(cursor)?;
        (end.saturating_sub(width), width.min(end))
    } else {
        (
            offset.map(number).transpose()?.unwrap_or_default() as u64,
            width,
        )
    };
    if skip > width * MAX_PAGE {
        return Err(QueryError::new("QUERY_PAGE_LIMIT_EXCEEDED"));
    }
    Ok(ConnectionWindow { skip, take })
}

/// Build edges for an already sliced, authorized page in display order.
pub fn connection_from_offset_page<T>(
    items: &[T],
    total: Option<u64>,
    skip: u64,
    take: Option<u64>,
) -> Result<OffsetConnection<'_, T>> {
    let count = items.len() as u64;
    let total_count = total.unwrap_or(count);
    let width = take.filter(|n| *n > 0).unwrap_or(count);
    if skip > SAFE || total_count > SAFE || width > SAFE {
        return Err(invalid());
    }
    let end = skip.checked_add(count).ok_or_else(invalid)?;
    let edges: Vec<_> = items
        .iter()
        .zip(skip..end)
        .map(|(node, offset)| {
            Ok(OffsetEdge {
                node,
                cursor: encode_offset_cursor(offset)?,
            })
        })
        .collect::<Result<_>>()?;
    let page_info = OffsetPageInfo {
        has_next_page: end < total_count && (items.is_empty() || end <= width * MAX_PAGE),
        has_previous_page: skip > 0,
        start_cursor: edges.first().map(|edge| edge.cursor.clone()),
        end_cursor: edges.last().map(|edge| edge.cursor.clone()),
    };
    Ok(OffsetConnection {
        nodes: items,
        edges,
        total_count,
        page_info,
    })
}
