// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::fmt;
use time::{OffsetDateTime, UtcOffset, format_description::well_known::Rfc3339};

pub const MIN_KEY_LENGTH: usize = 8;
pub const MAX_KEY_LENGTH: usize = 255;
pub const MAX_STORED_RESPONSE_BYTES: usize = 1024 * 1024;
pub const MIN_RETENTION_SECONDS: u32 = 60;
pub const MAX_RETENTION_SECONDS: u32 = 604_800;
pub const IDEMPOTENCY_KEY_HEADER: &str = "idempotency-key";
pub const IDEMPOTENCY_REPLAYED_HEADER: &str = "Idempotency-Replayed";
pub const IDEMPOTENCY_ORIGINAL_REQUEST_HEADER: &str = "Idempotency-Original-Request";
pub const RETRY_AFTER_HEADER: &str = "Retry-After";
pub const IDEMPOTENCY_KEY_MEMBER: &str = "idempotencyKey";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidRequest;
impl InvalidRequest {
    pub const fn code(self) -> &'static str {
        "IDEMPOTENCY_REQUEST_INVALID"
    }
}
impl fmt::Display for InvalidRequest {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("expected bounded JSON or UTF-8 data")
    }
}
impl std::error::Error for InvalidRequest {}

fn trim(s: &str) -> &str {
    s.trim_matches(|c: char| c == '\u{feff}' || (c.is_whitespace() && c != '\u{85}'))
}
fn json_string(s: &str) -> Result<String, InvalidRequest> {
    serde_json::to_string(s).map_err(|_| InvalidRequest)
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Position {
    Body,
    Arguments,
    Input,
}

fn encode(
    value: &Value,
    position: Position,
    depth: usize,
    remaining: &mut usize,
    out: &mut String,
) -> Result<(), InvalidRequest> {
    if depth > 64 || *remaining == 0 {
        return Err(InvalidRequest);
    }
    *remaining -= 1;
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(true) => out.push_str("true"),
        Value::Bool(false) => out.push_str("false"),
        Value::String(s) => out.push_str(&json_string(s)?),
        Value::Number(n) => {
            let value = n.as_f64().filter(|v| v.is_finite()).ok_or(InvalidRequest)?;
            out.push_str(ryu_js::Buffer::new().format(value));
        }
        Value::Array(values) => {
            if values.len() > *remaining {
                return Err(InvalidRequest);
            }
            out.push('[');
            for (i, item) in values.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                encode(item, Position::Body, depth + 1, remaining, out)?;
            }
            out.push(']');
        }
        Value::Object(map) => {
            let skip_key = position != Position::Body && map.contains_key(IDEMPOTENCY_KEY_MEMBER);
            if map.len() - usize::from(skip_key) > *remaining {
                return Err(InvalidRequest);
            }
            let mut fields: Vec<_> = map
                .iter()
                .filter(|(k, _)| !skip_key || *k != IDEMPOTENCY_KEY_MEMBER)
                .collect();
            // The map's internal order need not match UTF-16 code unit order.
            fields.sort_unstable_by(|a, b| a.0.encode_utf16().cmp(b.0.encode_utf16()));
            out.push('{');
            for (i, (key, item)) in fields.into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&json_string(key)?);
                out.push(':');
                let nested = if position == Position::Arguments && key == "input" {
                    Position::Input
                } else {
                    Position::Body
                };
                encode(item, nested, depth + 1, remaining, out)?;
            }
            out.push('}');
        }
    }
    Ok(())
}

fn stringify(value: &Value, position: Position) -> Result<String, InvalidRequest> {
    let mut text = String::new();
    let mut remaining = 100_000;
    encode(value, position, 0, &mut remaining, &mut text)?;
    Ok(text)
}
pub fn stable_stringify(value: &Value) -> Result<String, InvalidRequest> {
    stringify(value, Position::Body)
}

pub fn canonicalize_query(query: Option<&Value>) -> Result<String, InvalidRequest> {
    match query {
        None | Some(Value::Null) => Ok(String::new()),
        Some(Value::String(raw)) => {
            let trimmed = raw.strip_prefix('?').unwrap_or(raw);
            if trimmed.is_empty() {
                return Ok(String::new());
            }
            // URLSearchParams also strips one initial question mark when given a string.
            let text = trimmed.strip_prefix('?').unwrap_or(trimmed);
            let mut groups = Map::new();
            for (i, (key, value)) in url::form_urlencoded::parse(text.as_bytes()).enumerate() {
                if i >= 100_000 {
                    return Err(InvalidRequest);
                }
                let item = Value::String(value.into_owned());
                let slot = groups.entry(key.into_owned()).or_insert(Value::Null);
                match slot {
                    Value::Null => *slot = item,
                    Value::Array(list) => list.push(item),
                    _ => *slot = Value::Array(vec![slot.take(), item]),
                }
            }
            stable_stringify(&Value::Object(groups))
        }
        Some(value) => stable_stringify(value),
    }
}

pub fn canonicalize_path(path: &str) -> &str {
    path.split_once(['?', '#']).map_or(path, |(base, _)| base)
}

pub fn canonicalize_body(
    body: Option<&Value>,
    raw: Option<&[u8]>,
) -> Result<String, InvalidRequest> {
    let value = body.unwrap_or(&Value::Null);
    if !value.is_null() && !value.as_object().is_some_and(Map::is_empty) {
        return stable_stringify(value);
    }
    let Some(bytes) = raw else {
        return stable_stringify(value);
    };
    let text = std::str::from_utf8(bytes).map_err(|_| InvalidRequest)?;
    if trim(text).is_empty() {
        return stable_stringify(value);
    }
    match serde_json::from_str::<Value>(text) {
        Ok(parsed) => stable_stringify(&parsed),
        Err(error) => {
            // The decoder can stop before it decides whether the document is valid JSON.
            // Never shorten an over-limit document into an accepted fingerprint.
            let why = error.to_string();
            if why.starts_with("recursion limit exceeded")
                || why.starts_with("number out of range")
                || why.contains("surrogate")
                || why.contains("lone leading")
            {
                return Err(InvalidRequest);
            }
            Ok(text.to_owned())
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct HttpRequest<'a> {
    pub method: &'a str,
    pub path: &'a str,
    pub query: Option<&'a Value>,
    pub body: Option<&'a Value>,
    pub raw_body: Option<&'a [u8]>,
}
#[derive(Clone, Copy, Default)]
pub struct GraphqlRequest<'a> {
    pub operation: Option<&'a str>,
    pub field_name: &'a str,
    pub args: Option<&'a Value>,
}

/// The returned text may include sensitive inputs. Keep it out of logs.
pub fn canonical_http(request: HttpRequest<'_>) -> Result<String, InvalidRequest> {
    let values = [
        request.method.to_uppercase(),
        canonicalize_path(request.path).to_owned(),
        canonicalize_query(request.query)?,
        canonicalize_body(request.body, request.raw_body)?,
    ];
    serde_json::to_string(&values).map_err(|_| InvalidRequest)
}
/// The retry key is omitted only at the two supported argument positions.
pub fn canonical_graphql(request: GraphqlRequest<'_>) -> Result<String, InvalidRequest> {
    let args = match request.args {
        None | Some(Value::Null) => "{}".to_owned(),
        Some(value) => stringify(value, Position::Arguments)?,
    };
    let values = [
        request.operation.unwrap_or("mutation").to_lowercase(),
        request.field_name.to_owned(),
        args,
    ];
    serde_json::to_string(&values).map_err(|_| InvalidRequest)
}
fn fingerprint(canonical: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut hash = String::with_capacity(64);
    for byte in Sha256::digest(canonical.as_bytes()) {
        hash.push(HEX[usize::from(byte >> 4)] as char);
        hash.push(HEX[usize::from(byte & 15)] as char);
    }
    hash
}
pub fn build_request_hash(request: HttpRequest<'_>) -> Result<String, InvalidRequest> {
    Ok(fingerprint(&canonical_http(request)?))
}
pub fn build_graphql_request_hash(request: GraphqlRequest<'_>) -> Result<String, InvalidRequest> {
    Ok(fingerprint(&canonical_graphql(request)?))
}
pub fn key_from_resolver_args(args: &Value) -> Option<&Value> {
    args.get("input")
        .and_then(|v| v.get(IDEMPOTENCY_KEY_MEMBER))
        .or_else(|| args.get(IDEMPOTENCY_KEY_MEMBER))
}
pub fn normalize_key(key: Option<&str>) -> Option<&str> {
    key.map(trim).filter(|s| !s.is_empty())
}
pub fn clamp_retention_seconds(seconds: f64) -> Option<u32> {
    seconds.is_finite().then(|| {
        seconds
            .floor()
            .clamp(MIN_RETENTION_SECONDS.into(), MAX_RETENTION_SECONDS.into()) as u32
    })
}

fn timestamp(value: &str) -> Option<String> {
    let utc = OffsetDateTime::parse(value, &Rfc3339)
        .ok()?
        .checked_to_offset(UtcOffset::UTC)?;
    if !(0..=9999).contains(&utc.year()) {
        return None;
    }
    Some(format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
        utc.year(),
        u8::from(utc.month()),
        utc.day(),
        utc.hour(),
        utc.minute(),
        utc.second(),
        utc.millisecond()
    ))
}

#[derive(Clone, Copy)]
pub enum Claim<'a> {
    Granted,
    Replayed {
        status: Option<u16>,
        body: Option<&'a Value>,
        created_at: Option<&'a str>,
    },
    InFlight {
        retry_after_ms: Option<i64>,
    },
    ReusedKey {
        stored_hash: Option<&'a str>,
    },
    Unknown,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Plan<'a> {
    Skip,
    RequireKey,
    TooShort,
    TooLong,
    Execute,
    Replay {
        status: u16,
        body: Option<&'a Value>,
        replayed_at: Option<String>,
    },
    InFlight {
        retry_after_ms: u64,
    },
    ReusedKey {
        expected_hash_prefix: String,
        actual_hash_prefix: String,
    },
}
fn prefix(hash: Option<&str>) -> String {
    hash.unwrap_or_default().chars().take(8).collect()
}

/// With no storage outcome, Execute permits a claim attempt only.
/// Use Claim::Unknown when a claim result is unrecognized or unreadable.
pub fn plan_request<'a>(
    method: &str,
    key: Option<&str>,
    required: bool,
    request_hash: Option<&str>,
    claim: Option<Claim<'a>>,
) -> Plan<'a> {
    if matches!(method.to_uppercase().as_str(), "GET" | "HEAD" | "OPTIONS") {
        return Plan::Skip;
    }
    let Some(key) = normalize_key(key) else {
        return if required {
            Plan::RequireKey
        } else {
            Plan::Skip
        };
    };
    let len = key.encode_utf16().take(MAX_KEY_LENGTH + 1).count();
    if len < MIN_KEY_LENGTH {
        return Plan::TooShort;
    }
    if len > MAX_KEY_LENGTH {
        return Plan::TooLong;
    }
    match claim {
        None | Some(Claim::Granted) => Plan::Execute,
        Some(Claim::Replayed {
            status,
            body,
            created_at,
        }) => Plan::Replay {
            status: status.unwrap_or(200),
            body,
            replayed_at: created_at.and_then(timestamp),
        },
        Some(Claim::ReusedKey { stored_hash }) => Plan::ReusedKey {
            expected_hash_prefix: prefix(stored_hash),
            actual_hash_prefix: prefix(request_hash),
        },
        Some(Claim::InFlight { retry_after_ms }) => Plan::InFlight {
            retry_after_ms: retry_after_ms.unwrap_or_default().max(0) as u64,
        },
        Some(Claim::Unknown) => Plan::InFlight { retry_after_ms: 0 },
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StoredResponse {
    Empty,
    Stored(Value),
    Dropped,
}
pub fn serialize_response_for_storage(body: Option<&Value>, cap: usize) -> StoredResponse {
    match body {
        None | Some(Value::Null) => StoredResponse::Empty,
        Some(value) => match stable_stringify(value) {
            Ok(text) if text.len() <= cap => StoredResponse::Stored(value.clone()),
            _ => StoredResponse::Dropped,
        },
    }
}
