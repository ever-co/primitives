// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use std::fmt;

const CROCKFORD: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const HEX: &[u8; 16] = b"0123456789abcdef";

/// A failed precondition. Entropy is never included in the error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdError {
    Timestamp,
    Prefix,
    Entropy,
}

impl IdError {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Timestamp => "ID_TIMESTAMP_INVALID",
            Self::Prefix => "ID_PREFIX_INVALID",
            Self::Entropy => "ID_ENTROPY_INVALID",
        }
    }
}

impl fmt::Display for IdError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for IdError {}

fn valid_prefix(prefix: &str) -> bool {
    prefix.is_empty()
        || (prefix.len() <= 32
            && prefix.as_bytes()[0].is_ascii_lowercase()
            && prefix
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()))
}

/// Encode a millisecond timestamp and ten caller-supplied bytes as a ULID.
/// Use an empty prefix for the unprefixed form.
pub fn sortable_id(timestamp_ms: i64, entropy: &[u8], prefix: &str) -> Result<String, IdError> {
    if !(0..(1_i64 << 48)).contains(&timestamp_ms) {
        return Err(IdError::Timestamp);
    }
    if !valid_prefix(prefix) {
        return Err(IdError::Prefix);
    }
    if entropy.len() != 10 {
        return Err(IdError::Entropy);
    }
    let mut result = String::with_capacity(prefix.len() + 27);
    if !prefix.is_empty() {
        result.push_str(prefix);
        result.push('_');
    }

    // The highest group has only three significant bits.
    let bits = entropy
        .iter()
        .fold(timestamp_ms as u128, |n, &b| (n << 8) | u128::from(b));
    for position in (0..26).rev() {
        let digit = ((bits >> (position * 5)) & 31) as usize;
        result.push(char::from(CROCKFORD[digit]));
    }
    Ok(result)
}

/// Check the entire identifier, including the requested prefix and timestamp range.
#[must_use]
pub fn is_sortable_id(value: &str, prefix: &str) -> bool {
    if !valid_prefix(prefix) {
        return false;
    }
    let body = if prefix.is_empty() {
        value
    } else if let Some(key) = value.strip_prefix(prefix).and_then(|s| s.strip_prefix('_')) {
        key
    } else {
        return false;
    };
    body.len() == 26
        && matches!(body.as_bytes()[0], b'0'..=b'7')
        && body.bytes().all(|b| CROCKFORD.contains(&b))
}

/// Set the UUID version and variant while preserving the other 122 bits.
pub fn uuid_v4(entropy: &[u8]) -> Result<String, IdError> {
    if entropy.len() != 16 {
        return Err(IdError::Entropy);
    }
    let mut result = String::with_capacity(36);
    for (i, &byte) in entropy.iter().enumerate() {
        let b = match i {
            6 => (byte & 0x0f) | 0x40,
            8 => (byte & 0x3f) | 0x80,
            _ => byte,
        };
        result.push(char::from(HEX[usize::from(b >> 4)]));
        result.push(char::from(HEX[usize::from(b & 15)]));
        if matches!(i, 3 | 5 | 7 | 9) {
            result.push('-');
        }
    }
    Ok(result)
}

/// Accept only lowercase, hyphenated UUIDv4 strings with the specified variant.
#[must_use]
pub fn is_uuid_v4(value: &str) -> bool {
    value.len() == 36
        && value.bytes().enumerate().all(|(i, b)| match i {
            8 | 13 | 18 | 23 => b == b'-',
            14 => b == b'4',
            19 => matches!(b, b'8' | b'9' | b'a' | b'b'),
            _ => HEX.contains(&b),
        })
}
