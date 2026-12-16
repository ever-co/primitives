// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use aes_gcm::{
    Aes256Gcm, AesGcm, KeyInit,
    aead::{Aead, Payload, consts::U16},
    aes::Aes256,
};
use base64::{
    Engine as _,
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
};
use std::fmt;

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Format<'a> {
    Packed,
    Prefixed,
    Url,
    Hex,
    Bound {
        prefix: &'a str,
        source: &'a str,
        aad: &'a [u8],
    },
}

impl<'a> Format<'a> {
    fn context(self) -> Option<&'a [u8]> {
        match self {
            Self::Bound {
                prefix,
                source,
                aad,
            } => {
                let label = |value: &str| {
                    !value.is_empty()
                        && value
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
                };
                (label(prefix) && label(source) && !aad.is_empty()).then_some(aad)
            }
            _ => Some(&[]),
        }
    }

    fn iv_size(self) -> usize {
        if self == Self::Hex { 16 } else { 12 }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EnvelopeError {
    Open,
    Seal,
}

impl EnvelopeError {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Open => "ENVELOPE_OPEN_FAILED",
            Self::Seal => "ENVELOPE_SEAL_FAILED",
        }
    }
}

impl fmt::Display for EnvelopeError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for EnvelopeError {}

struct Parts {
    iv: Vec<u8>,
    tag: Vec<u8>,
    ciphertext: Vec<u8>,
}

type Legacy = AesGcm<Aes256, U16>;

/// The host must supply a fresh nonce for every seal under a key.
pub fn seal_envelope(
    plaintext: &[u8],
    key: &[u8],
    nonce: &[u8],
    format: Format<'_>,
) -> Result<String, EnvelopeError> {
    let fail = EnvelopeError::Seal;
    let payload = Payload {
        msg: plaintext,
        aad: format.context().ok_or(fail)?,
    };
    let mut body = if format == Format::Hex {
        let iv: [u8; 16] = nonce.try_into().map_err(|_| fail)?;
        Legacy::new_from_slice(key)
            .map_err(|_| fail)?
            .encrypt(&iv.into(), payload)
    } else {
        let iv: [u8; 12] = nonce.try_into().map_err(|_| fail)?;
        Aes256Gcm::new_from_slice(key)
            .map_err(|_| fail)?
            .encrypt(&iv.into(), payload)
    }
    .map_err(|_| fail)?;
    let tag = body.split_off(body.len().checked_sub(16).ok_or(fail)?);
    Ok(pack(
        &Parts {
            iv: nonce.to_vec(),
            tag,
            ciphertext: body,
        },
        format,
    ))
}

/// Verify the stored record against the caller's key, expected format and context.
pub fn open_envelope(
    value: &str,
    key: &[u8],
    format: Format<'_>,
) -> Result<Vec<u8>, EnvelopeError> {
    let fail = EnvelopeError::Open;
    let aad = format.context().ok_or(fail)?;
    let Parts {
        iv,
        tag,
        mut ciphertext,
    } = unpack(value, format)?;
    if tag.len() != 16 {
        return Err(fail);
    }
    ciphertext.extend_from_slice(&tag);
    let payload = Payload {
        msg: &ciphertext,
        aad,
    };
    if format == Format::Hex {
        let nonce: [u8; 16] = iv.try_into().map_err(|_| fail)?;
        Legacy::new_from_slice(key)
            .map_err(|_| fail)?
            .decrypt(&nonce.into(), payload)
    } else {
        let nonce: [u8; 12] = iv.try_into().map_err(|_| fail)?;
        Aes256Gcm::new_from_slice(key)
            .map_err(|_| fail)?
            .decrypt(&nonce.into(), payload)
    }
    .map_err(|_| fail)
}

const PREFIX: &str = "enc::v1::";
const HEX: &[u8] = b"0123456789abcdef";

fn encode_hex(bytes: &[u8]) -> String {
    let mut result = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        result.push(char::from(HEX[usize::from(byte >> 4)]));
        result.push(char::from(HEX[usize::from(byte & 15)]));
    }
    result
}

fn decode_hex(s: &str) -> Result<Vec<u8>, EnvelopeError> {
    fn digit(b: u8) -> Result<u8, EnvelopeError> {
        match b {
            b'0'..=b'9' => Ok(b - b'0'),
            b'a'..=b'f' => Ok(b - b'a' + 10),
            _ => Err(EnvelopeError::Open),
        }
    }
    let (pairs, leftover) = s.as_bytes().as_chunks::<2>();
    if !leftover.is_empty() {
        return Err(EnvelopeError::Open);
    }
    pairs
        .iter()
        .map(|&[a, b]| Ok((digit(a)? << 4) | digit(b)?))
        .collect()
}

fn pack(parts: &Parts, format: Format<'_>) -> String {
    let fields = [&parts.iv, &parts.tag, &parts.ciphertext];
    match format {
        Format::Hex => fields.map(|part| encode_hex(part)).join(":"),
        Format::Bound { prefix, source, .. } => {
            let encoded = fields.map(|part| URL_SAFE_NO_PAD.encode(part)).join(":");
            format!("{prefix}:{source}:{encoded}")
        }
        Format::Packed | Format::Prefixed | Format::Url => {
            let bytes = fields.map(Vec::as_slice).concat();
            if format == Format::Url {
                return URL_SAFE_NO_PAD.encode(bytes);
            }
            let mut out = if format == Format::Prefixed {
                String::from(PREFIX)
            } else {
                String::new()
            };
            STANDARD.encode_string(bytes, &mut out);
            out
        }
    }
}

fn unpack(value: &str, format: Format<'_>) -> Result<Parts, EnvelopeError> {
    let fail = EnvelopeError::Open;
    match format {
        Format::Packed | Format::Prefixed | Format::Url => {
            let body = if format == Format::Prefixed {
                value.strip_prefix(PREFIX).ok_or(fail)?
            } else {
                value
            };
            let engine = if format == Format::Url {
                &URL_SAFE_NO_PAD
            } else {
                &STANDARD
            };
            let raw = engine.decode(body).map_err(|_| fail)?;
            if raw.len() < 28 {
                return Err(fail);
            }
            Ok(Parts {
                iv: raw[..12].to_vec(),
                tag: raw[12..28].to_vec(),
                ciphertext: raw[28..].to_vec(),
            })
        }
        Format::Hex | Format::Bound { .. } => {
            let mut fields = value.split(':');
            if let Format::Bound { prefix, source, .. } = format
                && (fields.next() != Some(prefix) || fields.next() != Some(source))
            {
                return Err(fail);
            }
            let mut part = || -> Result<Vec<u8>, EnvelopeError> {
                let field = fields.next().ok_or(fail)?;
                if format == Format::Hex {
                    decode_hex(field)
                } else {
                    URL_SAFE_NO_PAD.decode(field).map_err(|_| fail)
                }
            };
            let iv = part()?;
            let tag = part()?;
            if iv.len() != format.iv_size() || tag.len() != 16 {
                return Err(fail);
            }
            let ciphertext = part()?;
            if fields.next().is_some() {
                return Err(fail);
            }
            Ok(Parts {
                iv,
                tag,
                ciphertext,
            })
        }
    }
}
