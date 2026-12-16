// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_idempotency::*;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fmt::Write;

type Failure = Box<dyn std::error::Error>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Vectors {
    plans: Vec<Row>,
    http: Vec<Request>,
    graphql: Vec<Request>,
    caps: Vec<Cap>,
    retention: Vec<(f64, u32)>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    input: Value,
    expected: Value,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    input: Value,
    canonical: String,
    hash: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Cap {
    body: Value,
    cap: usize,
    expected: Value,
}
fn vectors() -> Result<Vectors, Failure> {
    Ok(serde_json::from_str(include_str!(
        "../../../spec/idempotency/vectors/requests.json"
    ))?)
}

#[test]
fn shared_fingerprints() -> Result<(), Failure> {
    let data = vectors()?;
    assert_eq!((data.http.len(), data.graphql.len()), (18, 9));
    for row in data.http {
        let v = &row.input;
        let request = HttpRequest {
            method: v["method"].as_str().unwrap_or_default(),
            path: v["path"].as_str().unwrap_or_default(),
            query: v.get("query"),
            body: v.get("body"),
            raw_body: v["rawBody"].as_str().map(str::as_bytes),
        };
        assert_eq!(canonical_http(request)?, row.canonical);
        assert_eq!(build_request_hash(request)?, row.hash);
    }
    for row in data.graphql {
        let v = &row.input;
        let request = GraphqlRequest {
            operation: v["operation"].as_str(),
            field_name: v["fieldName"].as_str().unwrap_or_default(),
            args: v.get("args"),
        };
        assert_eq!(canonical_graphql(request)?, row.canonical);
        assert_eq!(build_graphql_request_hash(request)?, row.hash);
    }
    Ok(())
}
fn claim(v: &Value) -> Claim<'_> {
    match v["outcome"].as_str() {
        Some("CLAIMED") => Claim::Granted,
        Some("IN_FLIGHT") => Claim::InFlight {
            retry_after_ms: v["retryAfterMs"].as_i64(),
        },
        Some("REPLAYED") => Claim::Replayed {
            status: v["response"]["status"]
                .as_u64()
                .and_then(|n| u16::try_from(n).ok()),
            body: v["response"].get("body"),
            created_at: v["record"]["createdAt"].as_str(),
        },
        Some("REUSED_KEY") => Claim::ReusedKey {
            stored_hash: v["record"]["requestHash"].as_str(),
        },
        _ => Claim::Unknown,
    }
}
#[test]
fn shared_plans() -> Result<(), Failure> {
    let rows = vectors()?.plans;
    assert_eq!(rows.len(), 28);
    for row in rows {
        let v = &row.input;
        let value = &v["key"];
        let key = if value.is_array() {
            value[0].as_str()
        } else {
            value.as_str()
        };
        let result = plan_request(
            v["method"].as_str().unwrap_or_default(),
            key,
            v["required"] == true,
            v["requestHash"].as_str(),
            v.get("claim").map(claim),
        );
        let got = match result {
            Plan::Skip => json!({"action":"SKIP"}),
            Plan::Execute => json!({"action":"EXECUTE"}),
            Plan::RequireKey => json!({"action":"REQUIRE_KEY"}),
            Plan::TooShort => json!({"action":"INVALID_KEY","reason":"too-short"}),
            Plan::TooLong => json!({"action":"INVALID_KEY","reason":"too-long"}),
            Plan::Replay {
                status,
                body,
                replayed_at,
            } => {
                let mut out = json!({"action":"REPLAY","status":status});
                if let Some(value) = body {
                    out["body"] = value.clone();
                }
                if let Some(when) = replayed_at {
                    out["replayedAt"] = Value::String(when);
                }
                out
            }
            Plan::InFlight { retry_after_ms } => {
                json!({"action":"IN_FLIGHT","retryAfterMs":retry_after_ms})
            }
            Plan::ReusedKey {
                expected_hash_prefix,
                actual_hash_prefix,
            } => {
                json!({"action":"REUSED_KEY","expectedHashPrefix":expected_hash_prefix,"actualHashPrefix":actual_hash_prefix})
            }
        };
        assert_eq!(got, row.expected, "{v}");
    }
    Ok(())
}
#[test]
fn shared_storage_and_retention() -> Result<(), Failure> {
    let rows = vectors()?;
    assert_eq!((rows.caps.len(), rows.retention.len()), (8, 7));
    for row in rows.caps {
        let actual = match serialize_response_for_storage(Some(&row.body), row.cap) {
            StoredResponse::Empty => json!({"dropped":false}),
            StoredResponse::Dropped => json!({"dropped":true}),
            StoredResponse::Stored(data) => json!({"dropped":false,"stored":data}),
        };
        assert_eq!(actual, row.expected);
    }
    for (seconds, expected) in rows.retention {
        assert_eq!(clamp_retention_seconds(seconds), Some(expected));
    }
    assert_eq!(clamp_retention_seconds(f64::NAN), None);
    Ok(())
}

#[test]
fn form_data_and_bounds() -> Result<(), Failure> {
    for (raw, expected) in [
        ("a=&a=b", json!({"a":["","b"]})),
        ("key=%20", json!({"key":" "})),
        ("k+v&k%20v=&x=1", json!({"k v":["",""],"x":"1"})),
        ("??a=1", json!({"a":"1"})),
        (
            "constructor=x&__proto__=v",
            json!({"constructor":"x","__proto__":"v"}),
        ),
    ] {
        assert_eq!(
            canonicalize_query(Some(&json!(raw)))?,
            stable_stringify(&expected)?
        );
    }
    assert_eq!(canonicalize_body(None, Some(b"<tag/>"))?, "<tag/>");
    assert_eq!(canonicalize_body(None, Some(&[255])), Err(InvalidRequest));
    assert_eq!(canonicalize_body(None, Some(b"1e500")), Err(InvalidRequest));
    assert_eq!(
        canonicalize_body(None, Some(b"\xef\xbb\xbfraw"))?,
        "\u{feff}raw"
    );
    assert_eq!(
        key_from_resolver_args(
            &json!({"input":{"idempotencyKey":null},"idempotencyKey":"root-key"})
        ),
        Some(&Value::Null)
    );
    assert_eq!(normalize_key(Some("\u{feff}key\u{00a0}")), Some("key"));
    assert_eq!(normalize_key(Some("\u{85}key")), Some("\u{85}key"));
    let mut deep = Value::Null;
    for _ in 0..64 {
        deep = Value::Array(vec![deep]);
    }
    assert!(stable_stringify(&deep).is_ok());
    assert_eq!(
        stable_stringify(&Value::Array(vec![deep])),
        Err(InvalidRequest)
    );
    assert_eq!(
        stable_stringify(&Value::Array(vec![Value::Null; 100_000])),
        Err(InvalidRequest)
    );
    let instant = Claim::Replayed {
        status: Some(201),
        body: None,
        created_at: Some("2026-03-01T10:00:00.045+02:00"),
    };
    assert_eq!(
        plan_request("POST", Some("valid-key"), true, None, Some(instant)),
        Plan::Replay {
            status: 201,
            body: None,
            replayed_at: Some("2026-03-01T08:00:00.045Z".to_owned())
        }
    );
    Ok(())
}

#[test]
fn binary64_canonical_strings_match_ecmascript() -> Result<(), Failure> {
    let mut inputs = vec![
        -0.0,
        1e-7,
        1e-6,
        1e20,
        1e21,
        f64::from_bits(1),
        f64::MAX,
        9007199254740992.0,
        1.005,
        std::f64::consts::PI,
    ];
    let mut state = 0x9e3779b9u32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state
    };
    for _ in 0..8192 {
        let n = f64::from_bits((u64::from(next()) << 32) | u64::from(next()));
        if n.is_finite() {
            inputs.push(n);
        }
    }
    assert_eq!(inputs.len(), 8199);
    let mut encoded = Vec::new();
    for x in inputs {
        let str = stable_stringify(&json!(x))?;
        assert_eq!(canonicalize_body(None, Some(str.as_bytes()))?, str);
        encoded.push(str);
    }
    let mut hash = String::new();
    for byte in Sha256::digest(encoded.join("|").as_bytes()) {
        write!(&mut hash, "{byte:02x}")?;
    }
    assert_eq!(
        hash,
        "03fef7036c4015bd118c416c8e8cf8073136bee14b79bc485fbf66831ff60bc2"
    );
    Ok(())
}
