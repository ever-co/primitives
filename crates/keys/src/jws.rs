// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

//! Compact JWS with `EdDSA` (Ed25519): one signature format, no general or detached form.
//!
//! Signing puts `alg`, `kid` and `typ` in the protected header and serializes both JSON parts in
//! lexicographic member order with no white space. Verification checks, in order: three canonical
//! unpadded base64url parts (the signature's too), JSON-object header and payload, `alg == "EdDSA"`,
//! no `crit`, the `typ` the caller expects, the `kid` the caller's key carries, and only then the
//! signature (strict: no malleable signature).

use crate::{SigningKey, VerifyingKey, base64url};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde_json::{Map, Value};
use std::fmt;

/// The longest compact JWS this crate will decode: a document is a claim set, not a payload bus.
pub const MAX_TOKEN_LEN: usize = 64 * 1024;

/// The only algorithm this crate signs or verifies.
pub const ALGORITHM: &str = "EdDSA";

/// Why a compact JWS was refused.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JwsError {
    /// Not three canonical base64url parts with JSON-object header and payload.
    Malformed,
    /// `alg` is not `EdDSA`, or the header carries `crit`.
    Algorithm,
    /// `typ` is not the document type the caller expects.
    Type,
    /// The header names another key.
    Kid,
    /// The signature does not verify.
    Signature,
    /// A payload that is not a JSON object cannot be signed.
    Payload,
}

impl JwsError {
    /// The wire code, shared with the TypeScript twin.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Malformed => "JWS_MALFORMED",
            Self::Algorithm => "JWS_UNSUPPORTED_ALGORITHM",
            Self::Type => "JWS_UNEXPECTED_TYPE",
            Self::Kid => "JWS_UNEXPECTED_KID",
            Self::Signature => "JWS_INVALID_SIGNATURE",
            Self::Payload => "JWS_PAYLOAD_NOT_OBJECT",
        }
    }
}

impl fmt::Display for JwsError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::Malformed => "malformed JWS",
            Self::Algorithm => "unsupported algorithm",
            Self::Type => "unexpected typ",
            Self::Kid => "unexpected kid",
            Self::Signature => "invalid signature",
            Self::Payload => "the JWS payload must be a JSON object",
        })
    }
}

impl std::error::Error for JwsError {}

/// The canonical JSON of a JWS part: members in lexicographic order of their names by UTF-8 bytes,
/// no white space, the standard JSON escapes.
///
/// The order is written here rather than left to `serde_json`'s map order, because that order depends
/// on whether any other crate in the same build turned on `serde_json`'s `preserve_order` feature.
/// A signed document must not change shape because of a dependency another package chose.
fn canonical_json(value: &Value) -> String {
    match value {
        Value::Object(members) => {
            let mut ordered: Vec<(&String, &Value)> = members.iter().collect();
            ordered.sort_unstable_by(|left, right| left.0.as_bytes().cmp(right.0.as_bytes()));
            let mut out = String::from("{");
            for (index, (name, value)) in ordered.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                out.push_str(&json_string(name));
                out.push(':');
                out.push_str(&canonical_json(value));
            }
            out.push('}');
            out
        }
        Value::Array(items) => {
            let mut out = String::from("[");
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                out.push_str(&canonical_json(item));
            }
            out.push(']');
            out
        }
        scalar => scalar.to_string(),
    }
}

/// A JSON string with the standard escapes: `\b \f \n \r \t \\ \"`, and `\u00XX` for the other
/// control characters. Every other character stays the UTF-8 it already is.
fn json_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other if u32::from(other) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", u32::from(other)))
            }
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// A decoded compact JWS, signature not yet checked.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DecodedJws {
    /// The protected header.
    pub header: Map<String, Value>,
    /// The payload.
    pub claims: Map<String, Value>,
    signing_input: String,
    signature_b64: String,
}

impl DecodedJws {
    /// The header's `kid`, when present.
    #[must_use]
    pub fn kid(&self) -> Option<&str> {
        self.header.get("kid").and_then(Value::as_str)
    }

    /// The header's `typ`, when present.
    #[must_use]
    pub fn typ(&self) -> Option<&str> {
        self.header.get("typ").and_then(Value::as_str)
    }

    /// The bytes the signature covers: `<header b64>.<payload b64>`.
    #[must_use]
    pub fn signing_input(&self) -> &str {
        &self.signing_input
    }

    /// Checks `alg`, `typ` and `kid`, then the signature.
    ///
    /// # Errors
    /// [`JwsError`] naming the first rule that failed.
    pub fn verify(
        &self,
        key: &VerifyingKey,
        kid: &str,
        expected_typ: Option<&str>,
    ) -> Result<(), JwsError> {
        self.check_algorithm()?;
        if let Some(expected) = expected_typ
            && self.typ() != Some(expected)
        {
            return Err(JwsError::Type);
        }
        if self.kid() != Some(kid) {
            return Err(JwsError::Kid);
        }
        self.check_signature(key)
    }

    /// Checks `alg` and the signature under `key`, and nothing else: for a caller that chooses among
    /// keys it already trusts by trying each, where the header's `kid` is only a hint.
    ///
    /// # Errors
    /// [`JwsError::Algorithm`] or [`JwsError::Signature`].
    pub fn verify_signature(&self, key: &VerifyingKey) -> Result<(), JwsError> {
        self.check_algorithm()?;
        self.check_signature(key)
    }

    fn check_algorithm(&self) -> Result<(), JwsError> {
        if self.header.get("alg").and_then(Value::as_str) != Some(ALGORITHM)
            || self.header.contains_key("crit")
        {
            return Err(JwsError::Algorithm);
        }
        Ok(())
    }

    fn check_signature(&self, key: &VerifyingKey) -> Result<(), JwsError> {
        key.verify_b64(self.signing_input.as_bytes(), &self.signature_b64)
            .map_err(|_| JwsError::Signature)
    }
}

/// Decodes a compact JWS without verifying it, to learn its `kid` and `typ`.
///
/// # Errors
/// [`JwsError::Malformed`] when the token is too long, is not three canonical base64url parts, or a
/// JSON part is not an object.
pub fn decode(token: &str) -> Result<DecodedJws, JwsError> {
    if token.len() > MAX_TOKEN_LEN {
        return Err(JwsError::Malformed);
    }
    let mut parts = token.split('.');
    let (Some(header_b64), Some(payload_b64), Some(signature_b64), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(JwsError::Malformed);
    };
    let object = |part: &str| -> Result<Map<String, Value>, JwsError> {
        let bytes = base64url(part).ok_or(JwsError::Malformed)?;
        match serde_json::from_slice(&bytes) {
            Ok(Value::Object(map)) => Ok(map),
            _ => Err(JwsError::Malformed),
        }
    };
    // The signature part is canonical unpadded base64url too: a non-canonical part is a malformed
    // document, never a signature check. Its length is the signature check's problem.
    base64url(signature_b64).ok_or(JwsError::Malformed)?;
    Ok(DecodedJws {
        header: object(header_b64)?,
        claims: object(payload_b64)?,
        signing_input: format!("{header_b64}.{payload_b64}"),
        signature_b64: signature_b64.to_owned(),
    })
}

/// Signs `claims` as a compact JWS with the protected header `{"alg":"EdDSA","kid":<kid>,"typ":<typ>}`.
///
/// Both JSON parts are serialized in lexicographic member order with no white space, which is what
/// makes one token verify the same way in every twin.
///
/// # Errors
/// [`JwsError::Payload`] when `claims` is not a JSON object.
pub fn sign(
    key: &SigningKey,
    kid: &str,
    typ: Option<&str>,
    claims: &Value,
) -> Result<String, JwsError> {
    if !claims.is_object() {
        return Err(JwsError::Payload);
    }
    let mut header = Map::new();
    header.insert("alg".into(), Value::String(ALGORITHM.into()));
    header.insert("kid".into(), Value::String(kid.to_owned()));
    if let Some(typ) = typ {
        header.insert("typ".into(), Value::String(typ.to_owned()));
    }
    let header = URL_SAFE_NO_PAD.encode(canonical_json(&Value::Object(header)));
    let payload = URL_SAFE_NO_PAD.encode(canonical_json(claims));
    let signing_input = format!("{header}.{payload}");
    Ok(format!(
        "{signing_input}.{}",
        key.sign_b64(signing_input.as_bytes())
    ))
}
