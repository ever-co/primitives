// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_crypto_envelope::{EnvelopeError, Format, open_envelope, seal_envelope};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Vector {
    format: FormatSpec,
    key: String,
    nonce: String,
    plaintext: String,
    value: String,
}

#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum FormatSpec {
    Named(String),
    Bound {
        prefix: String,
        source: String,
        aad: String,
    },
}

fn hex(s: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    if !s.len().is_multiple_of(2)
        || !s
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err("invalid fixture bytes".into());
    }
    (0..s.len())
        .step_by(2)
        .map(|i| Ok(u8::from_str_radix(&s[i..i + 2], 16)?))
        .collect()
}

#[test]
fn shared_records() -> Result<(), Box<dyn std::error::Error>> {
    let rows: Vec<Vector> = serde_json::from_str(include_str!(
        "../../../spec/crypto-envelope/vectors/envelopes.json"
    ))?;
    assert_eq!(rows.len(), 30);
    let mut used = std::collections::BTreeSet::new();
    for row in rows {
        let aad;
        let format = match &row.format {
            FormatSpec::Named(name) => match name.as_str() {
                "packed" => Format::Packed,
                "prefixed" => Format::Prefixed,
                "url" => Format::Url,
                "hex" => Format::Hex,
                _ => return Err("unknown profile".into()),
            },
            FormatSpec::Bound {
                prefix,
                source,
                aad: text,
            } => {
                aad = hex(text)?;
                Format::Bound {
                    prefix,
                    source,
                    aad: &aad,
                }
            }
        };
        let mut key = hex(&row.key)?;
        let nonce = hex(&row.nonce)?;
        assert!(used.insert((row.key, row.nonce)));
        let plaintext = hex(&row.plaintext)?;
        assert_eq!(seal_envelope(&plaintext, &key, &nonce, format)?, row.value);
        assert_eq!(open_envelope(&row.value, &key, format)?, plaintext);
        key[0] ^= 1;
        assert_eq!(
            open_envelope(&row.value, &key, format),
            Err(EnvelopeError::Open)
        );
    }
    Ok(())
}

#[test]
fn input_boundaries() {
    let key = [5; 32];
    let seal = Err(EnvelopeError::Seal);
    for f in [
        Format::Packed,
        Format::Prefixed,
        Format::Url,
        Format::Hex,
        Format::Bound {
            prefix: "s1",
            source: "k",
            aad: b"row",
        },
    ] {
        assert_eq!(seal_envelope(&[], &key[..31], &[1; 12], f), seal);
        for size in [0, 11, 13, 15, 17] {
            assert_eq!(seal_envelope(b"v", &key, &vec![0; size], f), seal);
        }
        for bad in [
            "",
            "unsealed",
            "aa:bb:c",
            "é:x:y",
            "enc::v1::",
            "a::b",
            "s1:k:AA:BB:CC:",
        ] {
            assert_eq!(open_envelope(bad, &key, f), Err(EnvelopeError::Open));
        }
    }
    assert_eq!(seal_envelope(b"v", &key, &[4; 12], Format::Hex), seal);
    assert_eq!(seal_envelope(b"v", &key, &[4; 16], Format::Packed), seal);
    for (prefix, source, aad) in [("s:1", "k", "row"), ("s1", "", "row"), ("s1", "k", "")] {
        assert_eq!(
            seal_envelope(
                b"v",
                &key,
                &[4; 12],
                Format::Bound {
                    prefix,
                    source,
                    aad: aad.as_bytes()
                }
            ),
            seal
        );
    }
    assert_eq!(EnvelopeError::Seal.code(), "ENVELOPE_SEAL_FAILED");
    assert_eq!(EnvelopeError::Open.code(), "ENVELOPE_OPEN_FAILED");
}

#[test]
fn authenticates_every_field() -> Result<(), Box<dyn std::error::Error>> {
    let key = [61; 32];
    let profile = Format::Bound {
        prefix: "s1",
        source: "k",
        aad: b"row",
    };
    let stored = seal_envelope(b"sample", &key, &[2; 12], profile)?;
    for (prefix, source, aad) in [("s2", "k", "row"), ("s1", "j", "row"), ("s1", "k", "other")] {
        assert_eq!(
            open_envelope(
                &stored,
                &key,
                Format::Bound {
                    prefix,
                    source,
                    aad: aad.as_bytes()
                }
            ),
            Err(EnvelopeError::Open)
        );
    }
    let mut offset = 0;
    for (i, part) in stored.split(':').enumerate() {
        if i >= 2 {
            let mut changed = stored.clone();
            changed.replace_range(
                offset..offset + 1,
                if part.starts_with('A') { "B" } else { "A" },
            );
            assert_eq!(
                open_envelope(&changed, &key, profile),
                Err(EnvelopeError::Open)
            );
        }
        offset += part.len() + 1;
    }
    let packed = seal_envelope(&[], &key, &[3; 12], Format::Packed)?;
    assert_eq!(
        open_envelope(packed.trim_end_matches('='), &key, Format::Packed),
        Err(EnvelopeError::Open)
    );
    let url = seal_envelope(&[], &key, &[4; 12], Format::Url)?;
    assert_eq!(
        open_envelope(&(url + "=="), &key, Format::Url),
        Err(EnvelopeError::Open)
    );
    let hex = seal_envelope(&[], &key, &[0xab; 16], Format::Hex)?;
    assert_eq!(
        open_envelope(&hex.to_ascii_uppercase(), &key, Format::Hex),
        Err(EnvelopeError::Open)
    );
    Ok(())
}
