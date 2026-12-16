// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use ctutils::CtEq;
use data_encoding::{BASE32, BASE32_NOPAD};
use hmac::{Hmac, KeyInit, Mac};
use sha1::Sha1;
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

pub const TOTP_PERIOD_SECONDS: u64 = 30;
pub const TOTP_DIGITS: usize = 6;
pub const TOTP_SECRET_BYTES: usize = 20;
pub const RECOVERY_CODE_COUNT: usize = 10;
const MAX_BATCH: usize = 100;
const MAX_SAFE: u64 = (1 << 53) - 1;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OtpError {
    InvalidBytes,
    InvalidBase32,
    InvalidSeed,
    InvalidLabel,
    InvalidCount,
    EntropyFailed,
    InvalidRecovery,
    InvalidTime,
    DigestFailed,
}

impl OtpError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            OtpError::InvalidBytes => "OTP_INVALID_BYTES",
            OtpError::InvalidBase32 => "OTP_INVALID_BASE32",
            OtpError::InvalidSeed => "OTP_INVALID_SEED",
            OtpError::InvalidLabel => "OTP_INVALID_LABEL",
            OtpError::InvalidCount => "OTP_INVALID_COUNT",
            OtpError::EntropyFailed => "OTP_ENTROPY_FAILED",
            OtpError::InvalidRecovery => "OTP_INVALID_RECOVERY",
            OtpError::InvalidTime => "OTP_INVALID_TIME",
            OtpError::DigestFailed => "OTP_DIGEST_FAILED",
        }
    }
}

impl std::fmt::Display for OtpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for OtpError {}

#[must_use]
pub fn encode_base32(input: &[u8]) -> String {
    BASE32_NOPAD.encode(input)
}

pub fn decode_base32(input: &str) -> Result<Vec<u8>, OtpError> {
    let mut compact = Zeroizing::new(input.replace(' ', ""));
    compact.make_ascii_uppercase();
    // A single value cannot carry a second encoded block after its padding.
    let symbols = compact.trim_end_matches('=');
    if symbols.contains('=') || compact.len() - symbols.len() > 6 {
        return Err(OtpError::InvalidBase32);
    }
    let codec = if compact.ends_with('=') {
        &BASE32
    } else {
        &BASE32_NOPAD
    };
    codec
        .decode(compact.as_bytes())
        .map_err(|_| OtpError::InvalidBase32)
}

fn draw(
    source: &mut impl FnMut(usize) -> Option<Vec<u8>>,
    size: usize,
) -> Result<Zeroizing<Vec<u8>>, OtpError> {
    let bytes = Zeroizing::new(source(size).ok_or(OtpError::EntropyFailed)?);
    if bytes.len() != size {
        return Err(OtpError::EntropyFailed);
    }
    Ok(bytes)
}

pub fn generate_totp_secret(
    mut source: impl FnMut(usize) -> Option<Vec<u8>>,
) -> Result<String, OtpError> {
    let material = draw(&mut source, TOTP_SECRET_BYTES)?;
    Ok(encode_base32(&material))
}

fn bounded(value: &str) -> bool {
    value.encode_utf16().take(257).count() <= 256
}

fn seed(input: &str) -> Result<Zeroizing<Vec<u8>>, OtpError> {
    if !bounded(input) {
        return Err(OtpError::InvalidSeed);
    }
    let material = Zeroizing::new(decode_base32(input)?);
    if !(16..=64).contains(&material.len()) {
        return Err(OtpError::InvalidSeed);
    }
    Ok(material)
}

fn space(c: char) -> bool {
    c == '\u{feff}' || (c.is_whitespace() && c != '\u{85}')
}

fn label(value: &str) -> Result<String, OtpError> {
    if value.chars().any(char::is_control) {
        return Err(OtpError::InvalidLabel);
    }
    let cleaned = value.replace(':', "");
    let component = cleaned.trim_matches(space);
    if component.is_empty() {
        return Err(OtpError::InvalidLabel);
    }
    const HEX: &[u8] = b"0123456789ABCDEF";
    let mut encoded = String::with_capacity(component.len());
    for byte in component.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            encoded.push('%');
            encoded.push(char::from(HEX[usize::from(byte >> 4)]));
            encoded.push(char::from(HEX[usize::from(byte & 15)]));
        }
    }
    Ok(encoded)
}

/// The returned URI contains a credential. Never log it.
pub fn build_otpauth_url(issuer: &str, account: &str, secret: &str) -> Result<String, OtpError> {
    let issuer = label(issuer)?;
    let account = label(account)?;
    let secret = Zeroizing::new(encode_base32(&seed(secret)?));
    Ok(format!(
        "otpauth://totp/{issuer}:{account}?secret={}&issuer={issuer}&algorithm=SHA1&digits=6&period=30",
        secret.as_str()
    ))
}

pub fn time_step_at(epoch_ms: i64) -> Result<u64, OtpError> {
    let ms = u64::try_from(epoch_ms).map_err(|_| OtpError::InvalidTime)?;
    if ms > MAX_SAFE {
        return Err(OtpError::InvalidTime);
    }
    Ok(ms / (TOTP_PERIOD_SECONDS * 1000))
}

fn compact(input: &str) -> String {
    if !bounded(input) {
        return String::new();
    }
    input.chars().filter(|&c| c != '-' && !space(c)).collect()
}

#[must_use]
pub fn normalize_totp_code(input: &str) -> String {
    let code = compact(input);
    if code.len() == TOTP_DIGITS && code.bytes().all(|b| b.is_ascii_digit()) {
        code
    } else {
        String::new()
    }
}

fn matches(key: &[u8], step: u64, code: &[u8]) -> Option<bool> {
    let mut state = Hmac::<Sha1>::new_from_slice(key).ok()?;
    state.update(&step.to_be_bytes());
    let tag = state.finalize().into_bytes();
    let start = usize::from(tag[19] & 15);
    let slice: [u8; 4] = tag.get(start..start + 4)?.try_into().ok()?;
    let value = (u32::from_be_bytes(slice) & 0x7fff_ffff) % 1_000_000;
    let expected = Zeroizing::new(format!("{value:06}"));
    Some(bool::from(expected.as_bytes().ct_eq(code)))
}

/// The caller must commit a conditional enrollment update, even after a match.
#[must_use]
pub fn matching_time_step(
    secret: &str,
    input: &str,
    epoch_ms: i64,
    last_accepted: Option<u64>,
) -> Option<u64> {
    let code = Zeroizing::new(normalize_totp_code(input));
    if code.is_empty() {
        return None;
    }
    let current = time_step_at(epoch_ms).ok()?;
    let material = seed(secret).ok()?;
    let mut matched = None;
    for step in [Some(current), current.checked_sub(1), Some(current + 1)]
        .into_iter()
        .flatten()
    {
        let valid = matches(&material, step, code.as_bytes())?;
        if valid && matched.is_none() {
            matched = Some(step);
        }
    }
    matched.filter(|step| last_accepted.is_none_or(|last| *step > last))
}

pub fn generate_recovery_codes(
    mut source: impl FnMut(usize) -> Option<Vec<u8>>,
    count: usize,
) -> Result<Vec<String>, OtpError> {
    if !(1..=MAX_BATCH).contains(&count) {
        return Err(OtpError::InvalidCount);
    }
    let mut codes = Vec::with_capacity(count);
    for _ in 0..count {
        let material = draw(&mut source, 10)?;
        let encoded = Zeroizing::new(encode_base32(&material));
        let code = format!(
            "{}-{}-{}-{}",
            &encoded[0..4],
            &encoded[4..8],
            &encoded[8..12],
            &encoded[12..16]
        );
        if codes.contains(&code) {
            return Err(OtpError::EntropyFailed);
        }
        codes.push(code);
    }
    Ok(codes)
}

#[must_use]
pub fn normalize_recovery_code(input: &str) -> String {
    let code = compact(input);
    if code.len() == 16
        && code
            .bytes()
            .all(|b| b.is_ascii_alphabetic() || (b'2'..=b'7').contains(&b))
    {
        code.to_ascii_uppercase()
    } else {
        String::new()
    }
}

pub fn hash_recovery_code(input: &str) -> Result<String, OtpError> {
    let code = Zeroizing::new(normalize_recovery_code(input));
    if code.is_empty() {
        return Err(OtpError::InvalidRecovery);
    }
    Ok(data_encoding::HEXLOWER.encode(&Sha256::digest(code.as_bytes())))
}

/// A match is a candidate for an atomic removal from the current enrollment.
#[must_use]
pub fn find_recovery_code_hash<S: AsRef<str>>(hashes: &[S], input: &str) -> Option<String> {
    if hashes.is_empty() || hashes.len() > MAX_BATCH {
        return None;
    }
    let candidate = hash_recovery_code(input).ok()?;
    let mut found = 0usize;
    for hash in hashes {
        let value = hash.as_ref().as_bytes();
        if value.len() != 64
            || !value
                .iter()
                .all(|&b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return None;
        }
        found += usize::from(bool::from(value.ct_eq(candidate.as_bytes())));
    }
    (found == 1).then_some(candidate)
}
