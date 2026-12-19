// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

pub mod jws;

use base64::{
    Engine as _,
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
};
use ed25519_dalek::Signer as _;
use sha2::{Digest as _, Sha256};
use std::fmt;

/// What can go wrong with a key.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeyError {
    /// The seed is not 32 bytes of canonical standard base64.
    BadSeed,
    /// The public key is not canonical base64url of a valid Ed25519 point.
    BadPublicKey,
    /// The signature is malformed, non-canonical, or does not verify.
    InvalidSignature,
}

impl KeyError {
    /// The wire code, shared with the TypeScript twin.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::BadSeed => "KEY_BAD_SEED",
            Self::BadPublicKey => "KEY_BAD_PUBLIC_KEY",
            Self::InvalidSignature => "KEY_INVALID_SIGNATURE",
        }
    }
}

impl fmt::Display for KeyError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::BadSeed => "the seed must be 32 bytes of canonical base64",
            Self::BadPublicKey => "not a valid Ed25519 public key",
            Self::InvalidSignature => "invalid signature",
        })
    }
}

impl std::error::Error for KeyError {}

/// Removes the whitespace `str::trim` removes except NEL, plus a leading and trailing BOM —
/// the same trimming `ever-webhook-signature` applies to header parts.
fn trim_whitespace(text: &str) -> &str {
    text.trim_matches(|c: char| c == '\u{feff}' || (c.is_whitespace() && c != '\u{85}'))
}

/// Canonical unpadded base64url: decode, re-encode, require the original text back. The re-encode
/// check is what rejects padding, the standard alphabet, white space and stray low bits, whatever
/// the `base64` crate's own lenience happens to be.
pub(crate) fn base64url(text: &str) -> Option<Vec<u8>> {
    let bytes = URL_SAFE_NO_PAD.decode(text).ok()?;
    (URL_SAFE_NO_PAD.encode(&bytes) == text).then_some(bytes)
}

/// Canonical padded standard base64 of exactly 32 bytes: a key seed.
fn seed_bytes(seed_b64: &str) -> Option<[u8; 32]> {
    let text = trim_whitespace(seed_b64);
    let bytes = STANDARD.decode(text).ok()?;
    if STANDARD.encode(&bytes) != text {
        return None;
    }
    let seed: [u8; 32] = bytes.try_into().ok()?;
    Some(seed)
}

/// A private Ed25519 signing key: 32 seed bytes and the key id they imply.
pub struct SigningKey {
    inner: ed25519_dalek::SigningKey,
    kid: String,
}

impl core::fmt::Debug for SigningKey {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("SigningKey")
            .field("kid", &self.kid)
            .finish_non_exhaustive()
    }
}

impl SigningKey {
    /// A key from raw seed bytes. The host supplies the randomness: this primitive never reads an
    /// entropy source (the rule `ever-otp` follows — the caller passes fresh bytes in).
    #[must_use]
    pub fn from_seed(seed: &[u8; 32]) -> Self {
        let inner = ed25519_dalek::SigningKey::from_bytes(seed);
        Self {
            kid: kid_of(inner.verifying_key().as_bytes()),
            inner,
        }
    }

    /// A key from canonical padded standard base64 of its 32 seed bytes, after trimming the
    /// surrounding whitespace an environment variable carries.
    ///
    /// # Errors
    /// [`KeyError::BadSeed`] when the value is not canonical base64 of exactly 32 bytes.
    pub fn from_seed_b64(seed_b64: &str) -> Result<Self, KeyError> {
        seed_bytes(seed_b64).map_or(Err(KeyError::BadSeed), |seed| Ok(Self::from_seed(&seed)))
    }

    /// The key id: [`kid_of`] of the public half.
    #[must_use]
    pub fn kid(&self) -> &str {
        &self.kid
    }

    /// The public half.
    #[must_use]
    pub fn verifying_key(&self) -> VerifyingKey {
        VerifyingKey {
            inner: self.inner.verifying_key(),
            kid: self.kid.clone(),
        }
    }

    /// Signs bytes; the signature is canonical unpadded base64url of the 64 signature bytes.
    #[must_use]
    pub fn sign_b64(&self, message: &[u8]) -> String {
        URL_SAFE_NO_PAD.encode(self.inner.sign(message).to_bytes())
    }
}

/// A public Ed25519 verifying key, with the key id its bytes derive.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerifyingKey {
    inner: ed25519_dalek::VerifyingKey,
    kid: String,
}

impl VerifyingKey {
    /// A key from the JWK `x` member: canonical unpadded base64url of the 32 public-key bytes.
    ///
    /// # Errors
    /// [`KeyError::BadPublicKey`] when `x` is not canonical base64url of a valid point.
    pub fn from_x(x: &str) -> Result<Self, KeyError> {
        let bytes = base64url(x).ok_or(KeyError::BadPublicKey)?;
        let bytes: [u8; 32] = bytes.try_into().map_err(|_| KeyError::BadPublicKey)?;
        let inner =
            ed25519_dalek::VerifyingKey::from_bytes(&bytes).map_err(|_| KeyError::BadPublicKey)?;
        Ok(Self {
            kid: kid_of(inner.as_bytes()),
            inner,
        })
    }

    /// The key id.
    #[must_use]
    pub fn kid(&self) -> &str {
        &self.kid
    }

    /// Whether the key is the identity among Ed25519 points: every signature under such a key is
    /// forgeable, so no key set or root may carry one.
    #[must_use]
    pub fn is_weak(&self) -> bool {
        self.inner.is_weak()
    }

    /// The JWK `x` member: unpadded base64url of the 32 public-key bytes.
    #[must_use]
    pub fn x(&self) -> String {
        URL_SAFE_NO_PAD.encode(self.inner.as_bytes())
    }

    /// The 32 public-key bytes.
    #[must_use]
    pub fn public_key_bytes(&self) -> [u8; 32] {
        *self.inner.as_bytes()
    }

    /// Verifies a canonical unpadded base64url signature (strict: no malleable signature is
    /// accepted, and a non-canonical encoding is refused before any curve work).
    ///
    /// # Errors
    /// [`KeyError::InvalidSignature`] when the encoding is not canonical or the signature does not
    /// verify.
    pub fn verify_b64(&self, message: &[u8], signature_b64: &str) -> Result<(), KeyError> {
        let bytes = base64url(signature_b64).ok_or(KeyError::InvalidSignature)?;
        let bytes: [u8; 64] = bytes.try_into().map_err(|_| KeyError::InvalidSignature)?;
        let signature = ed25519_dalek::Signature::from_bytes(&bytes);
        self.inner
            .verify_strict(message, &signature)
            .map_err(|_| KeyError::InvalidSignature)
    }

    /// The RFC 7638 JWK thumbprint: unpadded base64url of the SHA-256 of the canonical JWK
    /// `{"crv":"Ed25519","kty":"OKP","x":"<x>"}` (members in lexicographic order, no white space).
    #[must_use]
    pub fn thumbprint(&self) -> String {
        let canonical = format!(
            "{{\"crv\":\"Ed25519\",\"kty\":\"OKP\",\"x\":\"{}\"}}",
            self.x()
        );
        URL_SAFE_NO_PAD.encode(Sha256::digest(canonical.as_bytes()))
    }

    /// The public key as a JWK (`kty=OKP`, `crv=Ed25519`), the members of RFC 8037 section 3.1.
    #[must_use]
    pub fn to_jwk(&self) -> serde_json::Value {
        serde_json::json!({
            "alg": "EdDSA",
            "crv": "Ed25519",
            "kid": self.kid,
            "kty": "OKP",
            "use": "sig",
            "x": self.x(),
        })
    }
}

/// The key id of a public key: unpadded base64url of the first 16 bytes of its SHA-256.
///
/// RFC 7515 section 4.1.4 keeps `kid` an opaque string; this is the derivation both twins use so
/// the same key always carries the same id.
#[must_use]
pub fn kid_of(public_key: &[u8; 32]) -> String {
    URL_SAFE_NO_PAD.encode(&Sha256::digest(public_key)[..16])
}
