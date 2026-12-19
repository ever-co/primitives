// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use serde_json::{Number, Value};

const MAX_DEPTH: usize = 64;
const MAX_EXACT: u64 = (1 << 53) - 1;

/// A larger number is not exact in every reader.
fn number(value: &Number) -> Option<String> {
    if let Some(whole) = value.as_i64() {
        return (whole.unsigned_abs() <= MAX_EXACT).then(|| whole.to_string());
    }
    let value = value.as_f64().filter(|v| v.abs() <= MAX_EXACT as f64)?;
    if value == 0.0 {
        return Some("0".to_owned());
    }
    Some(ryu_js::Buffer::new().format(value).to_owned())
}

fn encode(value: &Value, depth: usize, out: &mut String) -> Option<()> {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(value) => out.push_str(if *value { "true" } else { "false" }),
        Value::Number(value) => out.push_str(&number(value)?),
        Value::String(text) => out.push_str(&serde_json::to_string(text).ok()?),
        Value::Array(_) | Value::Object(_) if depth == MAX_DEPTH => return None,
        Value::Array(items) => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                encode(item, depth + 1, out)?;
            }
            out.push(']');
        }
        Value::Object(members) => {
            let mut members: Vec<_> = members.iter().collect();
            members.sort_unstable_by(|a, b| a.0.encode_utf16().cmp(b.0.encode_utf16()));
            out.push('{');
            for (index, (key, item)) in members.into_iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(key).ok()?);
                out.push(':');
                encode(item, depth + 1, out)?;
            }
            out.push('}');
        }
    }
    Some(())
}

/// Write JSON in its one form: keys in the order of their UTF-16 code units, no spare space, UTF-8.
/// `None` means that the value has no such form, for example a number that is not exact everywhere.
#[must_use]
pub fn write_sorted_json(value: &Value) -> Option<Vec<u8>> {
    let mut out = String::new();
    encode(value, 0, &mut out)?;
    Some(out.into_bytes())
}

/// Read JSON only if it is written in its one form.
#[must_use]
pub fn read_sorted_json(bytes: &[u8]) -> Option<Value> {
    let value = serde_json::from_slice(bytes).ok()?;
    (write_sorted_json(&value)? == bytes).then_some(value)
}
