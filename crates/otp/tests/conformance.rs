// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_otp::{
    OtpError, RECOVERY_CODE_COUNT, build_otpauth_url, decode_base32, encode_base32,
    find_recovery_code_hash, generate_recovery_codes, generate_totp_secret, hash_recovery_code,
    matching_time_step, normalize_recovery_code, normalize_totp_code, time_step_at,
};
use serde_json::Value;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
const CASES: &str = include_str!("../../../spec/otp/vectors/examples.json");

fn reference_seed() -> String {
    encode_base32(&b"1234567890".repeat(2))
}

fn text(field: &Value) -> Result<&str> {
    field.as_str().ok_or_else(|| "Expected text fixture".into())
}

#[test]
fn shared_recovery_digests_and_step_zero() -> Result {
    let rows = [
        (
            "abcd-efgh-ijkl-mnop",
            "e7e8b89c2721d290cc5f55425491ecd6831355e91063f20b39c22f9ec6a71f91",
        ),
        (
            "abcd-efgh-ij23-4567",
            "71847190281c099bf3107bf04ee2c6f680faa7b0890eb9e5cf94c980a3d654d3",
        ),
    ];
    for (input, digest) in rows {
        assert_eq!(hash_recovery_code(input)?, digest);
        assert_eq!(
            find_recovery_code_hash(&[digest], input).as_deref(),
            Some(digest)
        );
        assert_eq!(find_recovery_code_hash(&[digest, digest], input), None);
    }
    for invalid in ["MY======MY======", "MZXW6===MZXW6===", "MY=============="] {
        assert_eq!(decode_base32(invalid), Err(OtpError::InvalidBase32));
    }
    let seed = reference_seed();
    assert_eq!(matching_time_step(&seed, "755224", 0, None), Some(0));
    assert_eq!(matching_time_step(&seed, "755224", 0, Some(0)), None);
    for size in 0..=257 {
        let bytes: Vec<_> = (0..size).map(|value| (value % 256) as u8).collect();
        let text = encode_base32(&bytes);
        let padding = (8 - text.len() % 8) % 8;
        assert_eq!(
            decode_base32(&(text.to_ascii_lowercase() + &"=".repeat(padding)))?,
            bytes
        );
    }
    Ok(())
}

#[test]
fn shared_examples() -> Result {
    let rows: Value = serde_json::from_str(CASES)?;
    let mut count = 0;
    for (name, group) in rows.as_object().ok_or("Expected example groups")? {
        for row in group.as_array().ok_or("Expected examples")? {
            count += 1;
            let a = &row[0];
            let b = &row[1];
            match name.as_str() {
                "base32" => {
                    assert_eq!(encode_base32(text(a)?.as_bytes()), text(b)?);
                    assert_eq!(decode_base32(text(b)?)?, text(a)?.as_bytes());
                }
                "decode" => {
                    let decoded = decode_base32(text(a)?);
                    if b.is_null() {
                        assert_eq!(decoded, Err(OtpError::InvalidBase32));
                    } else {
                        assert_eq!(decoded?, text(b)?.as_bytes());
                    }
                }
                "steps" => {
                    let step = a
                        .as_i64()
                        .ok_or(OtpError::InvalidTime)
                        .and_then(time_step_at);
                    if b.is_null() {
                        assert_eq!(step, Err(OtpError::InvalidTime));
                    } else {
                        assert_eq!(Some(step?), b.as_u64());
                    }
                }
                "verify" => {
                    let time = a.as_i64().ok_or("Expected integer milliseconds")?;
                    let check = |last| {
                        matching_time_step(
                            &reference_seed(),
                            b.as_str().unwrap_or_default(),
                            time,
                            last,
                        )
                    };
                    let expected = row[2].as_u64();
                    assert_eq!(check(None), expected);
                    if let Some(step) = expected {
                        assert_eq!(check(Some(step)), None);
                        assert_eq!(check(Some(step + 1)), None);
                        assert_eq!(check(step.checked_sub(1)), expected);
                    }
                }
                "digits" => assert_eq!(
                    normalize_totp_code(a.as_str().unwrap_or_default()),
                    text(b)?
                ),
                "recovery" => {
                    let input = a.as_str().unwrap_or_default();
                    let expected = text(b)?;
                    assert_eq!(normalize_recovery_code(input), expected);
                    if expected.is_empty() {
                        assert_eq!(hash_recovery_code(input), Err(OtpError::InvalidRecovery));
                    } else {
                        let digest = hash_recovery_code(expected)?;
                        assert_eq!(hash_recovery_code(input)?, digest);
                        assert_eq!(
                            find_recovery_code_hash(&[digest.as_str()], input).as_ref(),
                            Some(&digest)
                        );
                    }
                }
                _ => return Err("Unknown group".into()),
            }
        }
    }
    assert_eq!(count, 77);
    Ok(())
}

#[test]
fn typed_input_and_enrollment() -> Result {
    let material = generate_totp_secret(|size| (size == 20).then(|| b"1234567890".repeat(2)))?;
    assert_eq!(material, reference_seed());
    let uri = build_otpauth_url(
        " Nor:th & South ",
        "A/B + π",
        &material.to_ascii_lowercase(),
    )?;
    let (path, query) = uri.split_once('?').ok_or("Missing enrollment query")?;
    assert_eq!(
        path,
        "otpauth://totp/North%20%26%20South:A%2FB%20%2B%20%CF%80"
    );
    let fields = query
        .split('&')
        .map(|pair| pair.split_once('=').ok_or("Malformed parameter"))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    // The sample seed comes from the public interoperability example above.
    assert_eq!(
        fields,
        [
            ("secret", material.as_str()),
            ("issuer", "North%20%26%20South"),
            ("algorithm", "SHA1"),
            ("digits", "6"),
            ("period", "30"),
        ]
    );
    for label in ["", ":", " x\n", "a\u{85}", "a\0b"] {
        assert_eq!(
            build_otpauth_url(label, "account", &material),
            Err(OtpError::InvalidLabel)
        );
    }
    assert_eq!(normalize_totp_code("001\u{feff}234"), "001234");
    assert_eq!(normalize_totp_code("001\u{85}234"), "");
    for length in [0, 15, 65] {
        assert_eq!(
            build_otpauth_url("a", "b", &encode_base32(&vec![1; length])),
            Err(OtpError::InvalidSeed)
        );
    }
    for length in [16, 20, 64] {
        assert!(build_otpauth_url("a", "b", &encode_base32(&vec![1; length])).is_ok());
    }
    assert_eq!(
        normalize_totp_code(&format!("{}123456", " ".repeat(250))),
        "123456"
    );
    assert_eq!(
        normalize_totp_code(&format!("{}123456", " ".repeat(251))),
        ""
    );
    assert!(matching_time_step("invalid", "755224", 0, None).is_none());
    Ok(())
}

#[test]
fn recovery_and_entropy_errors() -> Result {
    let mut value = 0u8;
    let mut draw = |size| {
        value += 1;
        Some(vec![value; size])
    };
    let codes = generate_recovery_codes(&mut draw, RECOVERY_CODE_COUNT)?;
    assert_eq!(codes.len(), 10);
    assert_eq!(generate_recovery_codes(&mut draw, 100)?.len(), 100);
    let inputs: Vec<String> = codes
        .iter()
        .map(|s| hash_recovery_code(s))
        .collect::<std::result::Result<_, _>>()?;
    for (code, digest) in codes.iter().zip(&inputs) {
        assert_eq!(code.split('-').map(str::len).collect::<Vec<_>>(), [4; 4]);
        assert_eq!(
            find_recovery_code_hash(&inputs, code).as_ref(),
            Some(digest)
        );
        assert!(find_recovery_code_hash(&[digest, digest], code).is_none());
        assert!(find_recovery_code_hash(&[digest.as_str(), "bad"], code).is_none());
        assert!(find_recovery_code_hash(&vec![digest; 101], code).is_none());
    }
    for count in [0, 101] {
        assert_eq!(
            generate_recovery_codes(|_| None, count),
            Err(OtpError::InvalidCount)
        );
    }
    assert_eq!(
        generate_recovery_codes(|size| Some(vec![0; size]), 2),
        Err(OtpError::EntropyFailed)
    );
    assert_eq!(generate_totp_secret(|_| None), Err(OtpError::EntropyFailed));
    assert_eq!(
        generate_totp_secret(|_| Some(vec![1; 19])),
        Err(OtpError::EntropyFailed)
    );
    assert_eq!(OtpError::InvalidTime.code(), "OTP_INVALID_TIME");
    Ok(())
}
