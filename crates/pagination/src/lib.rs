// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};
use std::fmt;

pub const MAX_LENGTH: usize = 512;
pub const DEFAULT_LIMIT: u16 = 200;
pub const MAX_LIMIT: u16 = 500;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CursorError {
    Invalid,
    Validation,
    SortMismatch,
}

impl CursorError {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Invalid => "QUERY_CURSOR_INVALID",
            Self::Validation => "VALIDATION_FAILED",
            Self::SortMismatch => "QUERY_CURSOR_SORT_MISMATCH",
        }
    }
}

impl fmt::Display for CursorError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for CursorError {}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "UPPERCASE")]
pub enum Direction {
    Asc,
    Desc,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct SortKey {
    pub field: String,
    pub direction: Direction,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Row {
    pub sort_value: String,
    pub id: String,
    pub fingerprint: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KeysetPosition {
    pub updated_at: String,
    pub id: String,
}

fn encode_text(raw: &str) -> Result<String, CursorError> {
    if raw.len() > MAX_LENGTH * 3 / 4 {
        return Err(CursorError::Validation);
    }
    Ok(URL_SAFE_NO_PAD.encode(raw))
}

fn decode_text(token: &str) -> Result<String, CursorError> {
    if token.is_empty() || token.len() > MAX_LENGTH {
        return Err(CursorError::Invalid);
    }
    let bytes = URL_SAFE_NO_PAD
        .decode(token)
        .map_err(|_| CursorError::Invalid)?;
    if URL_SAFE_NO_PAD.encode(&bytes) != token {
        return Err(CursorError::Invalid);
    }
    String::from_utf8(bytes).map_err(|_| CursorError::Invalid)
}

fn escape(value: &str) -> String {
    value.replace('%', "%25").replace('|', "%7C")
}

fn unescape(raw: &str) -> Result<String, CursorError> {
    let value = raw.replace("%7C", "|").replace("%25", "%");
    if escape(&value) != raw {
        return Err(CursorError::Invalid);
    }
    Ok(value)
}

/// Stable FNV-1a over UTF-16 code units, including both halves of non-BMP characters.
pub fn fingerprint(sort: &[SortKey]) -> Result<String, CursorError> {
    if sort.is_empty() {
        return Ok("00000000".into());
    }
    let mut hash = 0x811c9dc5_u32;
    let mut push = |unit: u16| {
        hash = (hash ^ u32::from(unit)).wrapping_mul(0x01000193);
    };
    for (i, key) in sort.iter().enumerate() {
        if key.field.is_empty() || key.field.starts_with('-') || key.field.contains(',') {
            return Err(CursorError::Validation);
        }
        if i > 0 {
            push(u16::from(b','));
        }
        if key.direction == Direction::Desc {
            push(u16::from(b'-'));
        }
        for unit in key.field.encode_utf16() {
            push(unit);
        }
    }
    Ok(format!("{hash:08x}"))
}

/// Supply the canonical sort text. A missing value is represented by the empty string.
pub fn encode_row(
    sort_value: &str,
    id: &str,
    order: Option<&[SortKey]>,
) -> Result<String, CursorError> {
    if id.is_empty() || id.len() > MAX_LENGTH || sort_value.len() > MAX_LENGTH {
        return Err(CursorError::Validation);
    }
    let mut text = format!("{}|{}", escape(sort_value), escape(id));
    if let Some(keys) = order {
        text.push('|');
        text.push_str(&fingerprint(keys)?);
    }
    encode_text(&text)
}

pub fn decode_row(token: &str) -> Result<Row, CursorError> {
    let text = decode_text(token)?;
    let mut fields = text.split('|');
    let sort_value = unescape(fields.next().ok_or(CursorError::Invalid)?)?;
    let id = unescape(fields.next().ok_or(CursorError::Invalid)?)?;
    let fingerprint = fields.next();
    if id.is_empty()
        || fields.next().is_some()
        || fingerprint.is_some_and(|s| {
            s.len() != 8
                || !s
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        })
    {
        return Err(CursorError::Invalid);
    }
    Ok(Row {
        sort_value,
        id,
        fingerprint: fingerprint.map(str::to_owned),
    })
}

pub fn decode_for_sort(token: &str, sort: &[SortKey]) -> Result<Row, CursorError> {
    let row = decode_row(token)?;
    if let Some(actual) = &row.fingerprint
        && *actual != fingerprint(sort)?
    {
        return Err(CursorError::SortMismatch);
    }
    Ok(row)
}

#[must_use]
pub fn keyset_limit(value: Option<f64>) -> u16 {
    match value {
        Some(n) if n.is_finite() => n.trunc().clamp(1.0, f64::from(MAX_LIMIT)) as u16,
        _ => DEFAULT_LIMIT,
    }
}

fn valid_id(id: &str) -> bool {
    id.len() == 36
        && id.bytes().enumerate().all(|(index, b)| match index {
            8 | 13 | 18 | 23 => b == b'-',
            _ => b.is_ascii_hexdigit(),
        })
}

fn valid_timestamp(text: &str) -> bool {
    let b = text.as_bytes();
    if !(19..=26).contains(&b.len()) || b.len() == 20 {
        return false;
    }
    if !b.iter().enumerate().all(|(i, byte)| match i {
        4 | 7 => *byte == b'-',
        10 => *byte == b' ',
        13 | 16 => *byte == b':',
        19 => *byte == b'.',
        _ => byte.is_ascii_digit(),
    }) {
        return false;
    }
    let pair = |i: usize| u16::from(b[i] - b'0') * 10 + u16::from(b[i + 1] - b'0');
    let year = pair(0) * 100 + pair(2);
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let days = match pair(5) {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    year > 0 && (1..=days).contains(&pair(8)) && pair(11) < 24 && pair(14) < 60 && pair(17) < 60
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Wire<'a> {
    v: u8,
    u: &'a str,
    i: &'a str,
}

pub fn encode_keyset(pos: &KeysetPosition) -> Result<String, CursorError> {
    if !valid_timestamp(&pos.updated_at) || !valid_id(&pos.id) {
        return Err(CursorError::Validation);
    }
    let wire = Wire {
        v: 1,
        u: &pos.updated_at,
        i: &pos.id,
    };
    encode_text(&serde_json::to_string(&wire).map_err(|_| CursorError::Validation)?)
}

pub fn decode_keyset(token: &str) -> Result<KeysetPosition, CursorError> {
    let text = decode_text(token)?;
    let wire: Wire<'_> = serde_json::from_str(&text).map_err(|_| CursorError::Invalid)?;
    if wire.v != 1 || !valid_timestamp(wire.u) || !valid_id(wire.i) {
        return Err(CursorError::Invalid);
    }
    let pos = KeysetPosition {
        updated_at: wire.u.into(),
        id: wire.i.into(),
    };
    if encode_keyset(&pos)? != token {
        return Err(CursorError::Invalid);
    }
    Ok(pos)
}
