// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_webhook_signature::{
    SignatureError, WEBHOOK_TOLERANCE_SECONDS, sign_webhook, verify_webhook,
};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Delivery {
    body: String,
    secrets: Vec<String>,
    timestamp: u64,
    header: String,
    checks: Vec<Check>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Check {
    secret: String,
    now: u64,
    tolerance: u64,
    valid: bool,
}

#[test]
fn shared_deliveries() -> Result<(), Box<dyn std::error::Error>> {
    let rows: Vec<Delivery> = serde_json::from_str(include_str!(
        "../../../spec/webhook-signature/vectors/deliveries.json"
    ))?;
    assert_eq!(rows.len(), 18);
    let mut count = 0;
    for row in rows {
        let keys: Vec<_> = row.secrets.iter().map(|s| s.as_bytes()).collect();
        let body = row.body.as_bytes();
        assert_eq!(sign_webhook(body, &keys, row.timestamp)?, row.header);
        for case in row.checks {
            assert_eq!(
                verify_webhook(
                    body,
                    &row.header,
                    case.secret.as_bytes(),
                    case.now,
                    case.tolerance
                ),
                case.valid
            );
            count += 1;
        }
    }
    assert_eq!(count, 114);
    Ok(())
}

#[test]
fn rotation_and_clock_boundaries() -> Result<(), SignatureError> {
    let body = b"\x00\xff\x09";
    let header = sign_webhook(body, &[b"current", b"old"], 500)?;
    for key in [b"current".as_slice(), b"old"] {
        for (now, ok) in [
            (199, false),
            (200, true),
            (500, true),
            (800, true),
            (801, false),
        ] {
            assert_eq!(
                verify_webhook(body, &header, key, now, WEBHOOK_TOLERANCE_SECONDS),
                ok
            );
        }
        assert!(!verify_webhook(b"\x00\xff", &header, key, 500, 0));
    }
    assert!(!verify_webhook(body, &header, b"", 500, 0));
    assert!(!verify_webhook(body, &header, b"current", 500, u64::MAX));
    assert!(!verify_webhook(body, &header, b"current", u64::MAX, 300));
    assert_eq!(sign_webhook(body, &[b"x", b""], 500), Err(SignatureError));
    assert_eq!(sign_webhook(body, &[], 500), Err(SignatureError));
    assert_eq!(
        sign_webhook(body, &[b"x"], 1_000_000_000_000_000),
        Err(SignatureError)
    );
    Ok(())
}

#[test]
fn fields_and_candidates() -> Result<(), Box<dyn std::error::Error>> {
    let header = sign_webhook(b"body", &[b"key"], 500)?;
    let (_, mac) = header.split_once("v1=").ok_or("missing field")?;
    let valid = |text: &str| verify_webhook(b"body", text, b"key", 500, 0);
    assert!(valid(&format!(
        "v1=??, \u{feff}t=500 ,foo=bar,t=501,v1={} ",
        mac.to_uppercase()
    )));
    assert!(valid(&format!("v1={},t=500", mac)));
    assert!(valid(&format!("\u{a0}{header}")));
    assert!(!valid(&format!("\u{85}{header}")));
    for prefix in [
        "t=,", "t=0500,", "t=+500,", "t=5e2,", "t=500.0,", "t= 500,", "t=0x1f4,",
    ] {
        assert!(!valid(&format!("{prefix}{header}")));
    }
    for text in ["", "t=500", "v1=00", "t=500,v1=//", "t=500,v1="] {
        assert!(!valid(text));
    }
    for bad in [
        "a".repeat(62) + "ÿ",
        "\u{80}".repeat(32),
        "g".repeat(64),
        format!("{mac}0"),
    ] {
        assert!(!valid(&format!("t=500,v1={bad}")));
        assert!(valid(&format!("v1={bad},{header}")));
    }
    Ok(())
}
