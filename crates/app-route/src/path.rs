// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use std::fmt;

/// The path has a form that two programs could read differently.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BadPath;

impl BadPath {
    #[must_use]
    pub const fn code(self) -> &'static str {
        "bad_path"
    }
}
impl fmt::Display for BadPath {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}
impl std::error::Error for BadPath {}

/// Read an escape at the start of the bytes.
pub(crate) fn escape(bytes: &[u8]) -> Option<u8> {
    let &[b'%', high, low, ..] = bytes else {
        return None;
    };
    let digit = |b: u8| char::from(b).to_digit(16);
    u8::try_from(digit(high)? * 16 + digit(low)?).ok()
}

fn decode_unreserved(segment: &str) -> Result<String, BadPath> {
    let mut out = String::with_capacity(segment.len());
    let mut rest = segment.as_bytes();
    while let Some(&byte) = rest.first() {
        if byte != b'%' {
            out.push(char::from(byte));
            rest = &rest[1..];
            continue;
        }
        let decoded = escape(rest).ok_or(BadPath)?;
        if decoded.is_ascii_alphanumeric() || matches!(decoded, b'.' | b'_' | b'~' | b'-') {
            out.push(char::from(decoded));
        } else {
            out.extend(rest[..3].iter().map(|b| char::from(b.to_ascii_uppercase())));
        }
        rest = &rest[3..];
    }
    Ok(out)
}

/// A zero byte, a backslash, an escape that needs a second decoding, or a dot segment that only
/// appears after decoding or that some servers see before a path parameter.
fn ambiguous(segment: &str) -> bool {
    let second_decoding = |tail: &str| {
        let digits = tail.as_bytes();
        digits.len() >= 2 && digits[..2].iter().all(u8::is_ascii_hexdigit)
    };
    let dot_segment = |part: &str| {
        let name = part.split(';').next().unwrap_or(part);
        matches!(name.split("%3B").next(), Some("." | ".."))
    };
    segment.contains("%00")
        || segment.contains("%5C")
        || segment.split("%25").skip(1).any(second_decoding)
        || segment.split("%2F").any(dot_segment)
}

/// Bring the path of a request, without its query, to the one form that is decided on and forwarded.
/// Raw characters outside printable ASCII, a query and a fragment are refused.
pub fn normalize_path(raw: &str) -> Result<String, BadPath> {
    let rest = raw.strip_prefix('/').ok_or(BadPath)?;
    if !rest
        .bytes()
        .all(|b| b.is_ascii_graphic() && !matches!(b, b'\\' | b'?' | b'#'))
    {
        return Err(BadPath);
    }
    let mut segments = Vec::new();
    let mut parts = rest.split('/').peekable();
    while let Some(part) = parts.next() {
        if matches!(part, "." | "..") {
            if part == ".." {
                segments.pop().ok_or(BadPath)?;
            }
            if parts.peek().is_none() {
                segments.push(String::new());
            }
            continue;
        }
        let segment = decode_unreserved(part)?;
        if ambiguous(&segment) {
            return Err(BadPath);
        }
        segments.push(segment);
    }
    Ok(format!("/{}", segments.join("/")))
}

/// Accept the place to return to after a sign-in: a path of the same host with an optional query.
/// `None` means that a browser could read it as another host, or that the path is refused.
#[must_use]
pub fn normalize_return_path(raw: &str) -> Option<String> {
    if !raw
        .bytes()
        .all(|b| b.is_ascii_graphic() && !matches!(b, b'\\' | b'#'))
    {
        return None;
    }
    let (path, query) = raw.split_at(raw.find('?').unwrap_or(raw.len()));
    let path = normalize_path(path).ok()?;
    if path.starts_with("//") || path.starts_with("/%2F") {
        return None;
    }
    Some(path + query)
}
