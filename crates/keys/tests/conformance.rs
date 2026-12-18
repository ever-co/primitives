// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

//! Shared-vector conformance for `ever-keys`, against `spec/keys/vectors/keys.json`.
//!
//! Every expected value in that file was produced outside this crate — RFC 8037 Appendix A.1-A.5, or
//! Node/OpenSSL applying `spec/keys/README.md` — so each assertion here is a cross-implementation
//! check: a change to this crate that disagrees with the published values fails.

use ever_errors::is_valid_code;
use ever_keys::{KeyError, SigningKey, VerifyingKey, jws, kid_of};
use serde::Deserialize;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

type TestResult = std::result::Result<(), Box<dyn std::error::Error>>;

const VECTORS: &str = include_str!("../../../spec/keys/vectors/keys.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Vectors {
    provenance: String,
    keys: Vec<Key>,
    signatures: Vec<RawSignature>,
    jws: Vec<JwsCase>,
    malformed: Vec<Malformed>,
    bad_keys: Vec<BadKey>,
    weak_key: WeakKey,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Key {
    name: String,
    seed_b64: String,
    public_key_x: String,
    kid: String,
    thumbprint: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RawSignature {
    name: String,
    source: String,
    key: String,
    message: String,
    signature_b64: String,
    valid: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct JwsCase {
    name: String,
    key: String,
    token: String,
    header_json: String,
    payload_json: String,
    signing_input: String,
    claims: Value,
    verify_key: String,
    verify_kid: String,
    verify_typ: Option<String>,
    signature_verifies: bool,
    expected_code: Option<String>,
    sign_round_trip: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Malformed {
    name: String,
    token: String,
    expected_code: String,
    decodes: Option<bool>,
    signature_verifies_under: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct BadKey {
    name: String,
    seed_b64: Option<String>,
    x: Option<String>,
    expected_code: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct WeakKey {
    name: String,
    x: String,
    node_outcome: NodeOutcome,
    note: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct NodeOutcome {
    accepted: bool,
    all_zero_signature_verifies: Option<bool>,
}

fn vectors() -> Result<Vectors, serde_json::Error> {
    serde_json::from_str(VECTORS)
}

fn seed_of<'a>(vectors: &'a Vectors, name: &str) -> Option<&'a str> {
    vectors
        .keys
        .iter()
        .find(|key| key.name == name)
        .map(|key| key.seed_b64.as_str())
}

fn key_by_name(vectors: &Vectors, name: &str) -> Result<SigningKey, String> {
    let seed =
        seed_of(vectors, name).ok_or_else(|| format!("no key named {name} in the vectors"))?;
    SigningKey::from_seed_b64(seed).map_err(|error| format!("{name}: {error}"))
}

/// The canonical JSON of a JWS part: members in lexicographic order of their names, no white space.
/// The sort goes through a `BTreeMap` so the expectation never depends on how `serde_json`'s own map
/// happens to order members in a given build.
fn sorted(value: &Value) -> Value {
    match value {
        Value::Object(members) => Value::Object(
            members
                .iter()
                .map(|(name, value)| (name.clone(), sorted(value)))
                .collect::<BTreeMap<String, Value>>()
                .into_iter()
                .collect::<Map<String, Value>>(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(sorted).collect()),
        other => other.clone(),
    }
}

fn canonical(value: &Value) -> String {
    serde_json::to_string(&sorted(value)).unwrap_or_default()
}

#[test]
fn seed_public_key_kid_and_thumbprint_match_the_published_values() -> TestResult {
    let vectors = vectors()?;
    assert!(vectors.provenance.contains("RFC 8037"));
    for row in &vectors.keys {
        let key = SigningKey::from_seed_b64(&row.seed_b64)?;
        let public = key.verifying_key();
        assert_eq!(public.x(), row.public_key_x, "{}: x", row.name);
        assert_eq!(key.kid(), row.kid, "{}: kid", row.name);
        assert_eq!(
            public.kid(),
            row.kid,
            "{}: kid of the public half",
            row.name
        );
        assert_eq!(
            public.thumbprint(),
            row.thumbprint,
            "{}: thumbprint",
            row.name
        );
        // The kid is recomputable from the public bytes alone.
        assert_eq!(kid_of(&public.public_key_bytes()), row.kid);
        // A seed reloads as the same key, and the JWK round trip keeps the id and the key.
        let again = SigningKey::from_seed_b64(&row.seed_b64)?;
        assert_eq!(again.verifying_key(), public);
        let from_jwk = VerifyingKey::from_x(&row.public_key_x)?;
        assert_eq!(from_jwk, public);
        assert_eq!(canonical(&public.to_jwk()), canonical(&from_jwk.to_jwk()));
        assert!(!public.is_weak(), "{}: a test key is not weak", row.name);
        // Debug never carries the seed.
        assert!(!format!("{key:?}").contains(&row.seed_b64));
    }
    Ok(())
}

#[test]
fn signatures_verify_and_refuse_across_implementations() -> TestResult {
    let vectors = vectors()?;
    for row in &vectors.signatures {
        let key = key_by_name(&vectors, &row.key)?;
        let public = key.verifying_key();
        if row.source == "node:crypto" && row.valid {
            // Node/OpenSSL produced this signature over this message; this crate's Ed25519 must
            // produce the same bytes. A refused row reuses a signature of another message, so the
            // bytes are not comparable there.
            assert_eq!(
                key.sign_b64(row.message.as_bytes()),
                row.signature_b64,
                "{}: Ed25519 is deterministic in both implementations",
                row.name
            );
        }
        let result = public.verify_b64(row.message.as_bytes(), &row.signature_b64);
        if row.valid {
            assert_eq!(result, Ok(()), "{}", row.name);
        } else {
            assert_eq!(result, Err(KeyError::InvalidSignature), "{}", row.name);
        }
    }
    Ok(())
}

#[test]
fn documents_are_signed_and_verified_as_the_vectors_record() -> TestResult {
    let vectors = vectors()?;
    for row in &vectors.jws {
        let decoded = jws::decode(&row.token).map_err(|error| format!("{}: {error}", row.name))?;
        assert_eq!(
            canonical(&Value::Object(decoded.header.clone())),
            row.header_json
        );
        assert_eq!(
            canonical(&Value::Object(decoded.claims.clone())),
            row.payload_json
        );
        assert_eq!(decoded.signing_input(), row.signing_input);

        if row.sign_round_trip {
            let key = key_by_name(&vectors, &row.key)?;
            let kid = decoded
                .kid()
                .ok_or_else(|| format!("{}: no kid", row.name))?;
            let signed = jws::sign(&key, kid, decoded.typ(), &row.claims)?;
            assert_eq!(signed, row.token, "{}: one token, both twins", row.name);
        }

        let verify_key = key_by_name(&vectors, &row.verify_key)?.verifying_key();
        let result = decoded.verify(&verify_key, &row.verify_kid, row.verify_typ.as_deref());
        match &row.expected_code {
            None => assert_eq!(result, Ok(()), "{}", row.name),
            Some(code) => assert_eq!(
                result.map_err(|error| error.code()),
                Err(code.as_str()),
                "{}",
                row.name
            ),
        }
        // The signature alone, with the header's kid treated as a hint.
        assert_eq!(
            decoded.verify_signature(&verify_key).is_ok(),
            row.signature_verifies,
            "{}: signature check alone",
            row.name
        );
    }
    Ok(())
}

#[test]
fn malformed_documents_are_refused_before_any_curve_work() -> TestResult {
    let vectors = vectors()?;
    for row in &vectors.malformed {
        let decoded = jws::decode(&row.token);
        if row.decodes == Some(true) {
            let decoded = decoded.map_err(|error| format!("{}: {error}", row.name))?;
            let name = row
                .signature_verifies_under
                .as_ref()
                .ok_or_else(|| format!("{}: no key named", row.name))?;
            let key = key_by_name(&vectors, name)?.verifying_key();
            assert_eq!(
                decoded.verify_signature(&key).map_err(|error| error.code()),
                Err(row.expected_code.as_str()),
                "{}",
                row.name
            );
            continue;
        }
        assert_eq!(
            decoded.map(|_| ()).map_err(|error| error.code()),
            Err(row.expected_code.as_str()),
            "{}",
            row.name
        );
    }
    Ok(())
}

#[test]
fn seeds_and_public_keys_that_are_not_canonical_are_refused() -> TestResult {
    let vectors = vectors()?;
    for row in &vectors.bad_keys {
        if let Some(seed) = &row.seed_b64 {
            let result = SigningKey::from_seed_b64(seed).map(|_| ());
            assert_eq!(
                result.err().map(|error| error.code()),
                Some(row.expected_code.as_str()),
                "{}",
                row.name
            );
        }
        if let Some(x) = &row.x {
            assert_eq!(
                VerifyingKey::from_x(x)
                    .map(|_| ())
                    .map_err(|error| error.code()),
                Err(row.expected_code.as_str()),
                "{}",
                row.name
            );
        }
    }
    Ok(())
}

#[test]
fn the_identity_point_is_recognized_and_verifies_nothing() -> TestResult {
    let vectors = vectors()?;
    let row = &vectors.weak_key;
    assert!(row.node_outcome.accepted, "Node accepts the identity point");
    assert_eq!(row.node_outcome.all_zero_signature_verifies, Some(false));
    assert!(!row.note.is_empty());
    let public = VerifyingKey::from_x(&row.x)?;
    assert!(public.is_weak(), "{}", row.name);
    // 64 zero bytes in canonical unpadded base64url (86 characters of the first alphabet symbol).
    assert_eq!(
        public.verify_b64(b"payload", &"A".repeat(86)),
        Err(KeyError::InvalidSignature),
        "a signature under a forgeable key is never accepted",
    );
    Ok(())
}

#[test]
fn every_code_the_vectors_name_is_a_valid_domain_error_code() -> TestResult {
    let codes = [
        KeyError::BadSeed.code(),
        KeyError::BadPublicKey.code(),
        KeyError::InvalidSignature.code(),
        jws::JwsError::Malformed.code(),
        jws::JwsError::Algorithm.code(),
        jws::JwsError::Type.code(),
        jws::JwsError::Kid.code(),
        jws::JwsError::Signature.code(),
        jws::JwsError::Payload.code(),
    ];
    for code in codes {
        assert!(is_valid_code(code), "{code} is not a valid code");
    }
    let vectors = vectors()?;
    let named: Vec<&str> = vectors
        .jws
        .iter()
        .filter_map(|row| row.expected_code.as_deref())
        .chain(
            vectors
                .malformed
                .iter()
                .map(|row| row.expected_code.as_str()),
        )
        .chain(
            vectors
                .bad_keys
                .iter()
                .map(|row| row.expected_code.as_str()),
        )
        .collect();
    assert!(named.len() >= 12, "the shared vectors must name the codes");
    for code in &named {
        assert!(
            codes.contains(code),
            "{code} is not a code this crate returns"
        );
    }
    Ok(())
}

#[test]
fn a_payload_that_is_not_an_object_is_refused() {
    let key = SigningKey::from_seed(&[3; 32]);
    for claims in [Value::Array(vec![]), Value::Null, Value::from("text")] {
        assert_eq!(
            jws::sign(&key, "kid", None, &claims).map_err(|error| error.code()),
            Err("JWS_PAYLOAD_NOT_OBJECT"),
        );
    }
    // The token length limit is a rule of the contract, not of memory.
    let long = format!(
        "{}.{repeat}",
        "eyJhbGciOiJFZERTQSJ9",
        repeat = "A".repeat(70 * 1024)
    );
    assert_eq!(
        jws::decode(&long).map_err(|error| error.code()),
        Err("JWS_MALFORMED"),
    );
}

#[test]
fn an_empty_signature_part_decodes_and_then_fails_as_a_signature() -> TestResult {
    let key = SigningKey::from_seed(&[4; 32]);
    let token = jws::sign(&key, key.kid(), None, &serde_json::json!({"a": 1}))?;
    let (input, signature) = token
        .rsplit_once('.')
        .ok_or("a signed token has three parts")?;
    let decoded = jws::decode(&format!("{input}."))?;
    assert_eq!(
        decoded
            .verify_signature(&key.verifying_key())
            .map_err(|error| error.code()),
        Err("JWS_INVALID_SIGNATURE"),
        "an empty signature part is zero bytes, not a signature",
    );
    for bad in [
        format!("{token}\n"),
        format!("{token}="),
        format!("{input}.{}", "+".repeat(signature.len())),
        format!("{input}{}B", &signature[..signature.len() - 1]),
    ] {
        assert_eq!(
            jws::decode(&bad).map_err(|error| error.code()),
            Err("JWS_MALFORMED"),
            "{bad}"
        );
    }
    Ok(())
}
