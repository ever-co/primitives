// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use std::fmt::{self, Write};

pub const WEBHOOK_TOLERANCE_SECONDS: u64 = 300;
const MAX_TIMESTAMP: u64 = 999_999_999_999_999;
const MAX_SAFE: u64 = (1 << 53) - 1;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SignatureError;

impl SignatureError {
    #[must_use]
    pub const fn code(self) -> &'static str {
        "WEBHOOK_SIGN_FAILED"
    }
}

impl fmt::Display for SignatureError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("Could not sign the delivery.")
    }
}
impl std::error::Error for SignatureError {}

fn mac(body: &[u8], key: &[u8], time: &str) -> Result<Hmac<Sha256>, SignatureError> {
    if key.is_empty() {
        return Err(SignatureError);
    }
    let mut state = Hmac::<Sha256>::new_from_slice(key).map_err(|_| SignatureError)?;
    state.update(time.as_bytes());
    state.update(b".");
    state.update(body);
    Ok(state)
}

/// Supply current and previous keys in delivery order.
pub fn sign_webhook(body: &[u8], keys: &[&[u8]], timestamp: u64) -> Result<String, SignatureError> {
    if keys.is_empty() || timestamp > MAX_TIMESTAMP {
        return Err(SignatureError);
    }
    let time = timestamp.to_string();
    let mut header = format!("t={time}");
    for key in keys {
        let bytes = mac(body, key, &time)?.finalize().into_bytes();
        header.push_str(",v1=");
        for byte in bytes {
            write!(header, "{byte:02x}").map_err(|_| SignatureError)?;
        }
    }
    Ok(header)
}

fn decode(input: &str) -> Option<[u8; 32]> {
    fn digit(b: u8) -> Option<u8> {
        match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            b'A'..=b'F' => Some(b - b'A' + 10),
            _ => None,
        }
    }
    if input.len() != 64 {
        return None;
    }
    let mut result = [0; 32];
    for (out, pair) in result.iter_mut().zip(input.as_bytes().as_chunks::<2>().0) {
        *out = (digit(pair[0])? << 4) | digit(pair[1])?;
    }
    Some(result)
}

fn trim_part(text: &str) -> &str {
    // Match String.trim in ECMAScript, including BOM and excluding NEL.
    text.trim_matches(|c: char| c == '\u{feff}' || (c.is_whitespace() && c != '\u{85}'))
}

/// Check a raw delivery using the receiver's explicit clock and inclusive tolerance.
#[must_use]
pub fn verify_webhook(body: &[u8], header: &str, secret: &[u8], now: u64, tolerance: u64) -> bool {
    if now > MAX_SAFE || tolerance > MAX_SAFE {
        return false;
    }
    let parts = header.split(',').map(trim_part);
    let Some(time) = parts.clone().find_map(|part| part.strip_prefix("t=")) else {
        return false;
    };
    if time.is_empty()
        || time.len() > 15
        || (time.starts_with('0') && time.len() != 1)
        || !time.bytes().all(|c| c.is_ascii_digit())
    {
        return false;
    }
    let Ok(timestamp) = time.parse::<u64>() else {
        return false;
    };
    if timestamp.abs_diff(now) > tolerance {
        return false;
    }
    let Ok(state) = mac(body, secret, time) else {
        return false;
    };
    let mut matched = false;
    for tag in parts.filter_map(|part| part.strip_prefix("v1=").and_then(decode)) {
        matched |= state.clone().verify_slice(&tag).is_ok();
    }
    matched
}
