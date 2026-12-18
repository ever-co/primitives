// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

//! Shared-vector conformance for `ever-webhooks`, against `spec/webhooks/vectors/targets.json`.
//!
//! Every expected value in that file was decided outside this crate: the address judgement names the
//! row of `spec/outbound-guard/vectors/targets.json` that carries it, and the host and port were read
//! off Node's WHATWG URL parser. Each assertion here is therefore a cross-implementation check.

use ever_errors::is_valid_code;
use ever_webhooks::{MAX_URL_LEN, Refusal, Target, find_header, is_loopback_address};
use serde::Deserialize;

type TestResult = std::result::Result<(), Box<dyn std::error::Error>>;

const VECTORS: &str = include_str!("../../../spec/webhooks/vectors/targets.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Vectors {
    provenance: String,
    loopback_names: Vec<String>,
    targets: Vec<TargetCase>,
    headers: Vec<HeaderCase>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct TargetCase {
    name: String,
    url: String,
    at: String,
    door: bool,
    expected_code: Option<String>,
    expected_host: Option<String>,
    expected_port: Option<u16>,
    address: Option<Address>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Address {
    literal: String,
    family: Option<u8>,
    basis: String,
    loopback: Option<bool>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct HeaderCase {
    name: String,
    headers: Vec<(String, String)>,
    wanted: String,
    expected_value: Option<String>,
}

fn refusal_code(refusal: Option<Refusal>) -> Option<&'static str> {
    refusal.map(Refusal::code)
}

#[test]
fn every_target_case_is_approved_or_refused_as_the_vectors_record() -> TestResult {
    let vectors = serde_json::from_str::<Vectors>(VECTORS)?;
    assert!(vectors.provenance.contains("outbound-guard"));
    assert!(
        vectors.targets.len() >= 8,
        "the shared vectors must cover allow and refuse for loopback, private, link-local, public v4 and v6"
    );
    for row in &vectors.targets {
        let result = match row.at.as_str() {
            "registration" => ever_webhooks::registration_target(&row.url, row.door),
            "delivery" => ever_webhooks::delivery_target(&row.url, row.door),
            other => return Err(format!("{}: unknown step {other}", row.name).into()),
        };
        let code = refusal_code(result.as_ref().err().copied());
        assert_eq!(
            code,
            row.expected_code.as_deref(),
            "{}: {}",
            row.name,
            row.url
        );
        if let Ok(target) = &result {
            assert_eq!(
                target.host.as_deref(),
                row.expected_host.as_deref(),
                "{}: the host the resolver is asked for",
                row.name
            );
            assert_eq!(
                target.port,
                row.expected_port.unwrap_or(443),
                "{}: port",
                row.name
            );
        }
    }
    Ok(())
}

#[test]
fn the_address_literals_carry_their_published_basis() -> TestResult {
    let vectors = serde_json::from_str::<Vectors>(VECTORS)?;
    let mut judged = 0;
    for row in &vectors.targets {
        let Some(address) = &row.address else {
            continue;
        };
        judged += 1;
        assert!(!address.basis.is_empty(), "{}: no basis named", row.name);
        // A parsed literal host is IPv4 or IPv6, and a v6 literal always carries a colon.
        let family = if address.literal.contains(':') { 6 } else { 4 };
        assert_eq!(address.family, Some(family), "{}: family", row.name);
        // The loopback set the development door admits is the one the vectors list, and the vector
        // row marks it too.
        let listed = vectors.loopback_names.contains(&address.literal);
        assert_eq!(
            is_loopback_address(&address.literal),
            listed,
            "{}: {}",
            row.name,
            address.literal
        );
        assert_eq!(
            address.loopback == Some(true),
            listed,
            "{}: {}",
            row.name,
            address.literal
        );
    }
    assert!(judged >= 8, "address cases must carry their basis");
    Ok(())
}

#[test]
fn the_url_length_limit_is_the_documented_one() {
    const PREFIX: &str = "https://hooks.example.com/";
    let at_the_limit = format!("{PREFIX}{}", "y".repeat(MAX_URL_LEN - PREFIX.len()));
    assert_eq!(at_the_limit.len(), MAX_URL_LEN);
    assert!(ever_webhooks::registration_target(&at_the_limit, false).is_ok());
    let over = format!("{at_the_limit}z");
    assert_eq!(
        ever_webhooks::registration_target(&over, false).map_err(|error| error.code()),
        Err("URL_TOO_LONG"),
    );
}

#[test]
fn header_field_names_compare_as_http_compares_them() -> TestResult {
    let vectors = serde_json::from_str::<Vectors>(VECTORS)?;
    for row in &vectors.headers {
        let pairs: Vec<(&str, &str)> = row
            .headers
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        assert_eq!(
            find_header(&pairs, &row.wanted),
            row.expected_value.as_deref(),
            "{}",
            row.name
        );
    }
    Ok(())
}

#[test]
fn every_code_is_a_valid_domain_error_code() {
    let codes = [
        Refusal::UrlTooLong.code(),
        Refusal::InvalidUrl.code(),
        Refusal::InsecureUrl.code(),
        Refusal::PortNotAllowed.code(),
        Refusal::Credentials.code(),
        Refusal::AddressRefused.code(),
    ];
    for code in codes {
        assert!(is_valid_code(code), "{code} is not a valid code");
    }
    let vectors = serde_json::from_str::<Vectors>(VECTORS).ok();
    if let Some(vectors) = vectors {
        for row in &vectors.targets {
            if let Some(code) = &row.expected_code {
                assert!(
                    codes.contains(&code.as_str()),
                    "{}: {code} is not a code this crate returns",
                    row.name
                );
            }
        }
    }
}

#[test]
fn a_target_reports_the_host_and_port_only() {
    // An IP literal never becomes a host name, and a name is never judged here.
    assert_eq!(
        ever_webhooks::registration_target("https://1.1.1.1/orders", false),
        Ok(Target {
            host: None,
            port: 443
        }),
    );
    assert_eq!(
        ever_webhooks::registration_target("https://hooks.example.com/orders", false),
        Ok(Target {
            host: Some("hooks.example.com".to_owned()),
            port: 443
        }),
    );
    assert_eq!(
        ever_webhooks::registration_target("https://[2606:4700:4700::1111]/orders", false),
        Ok(Target {
            host: None,
            port: 443
        }),
    );
    assert_eq!(
        ever_webhooks::delivery_target("https://1.1.1.1:8443/orders", false),
        Ok(Target {
            host: None,
            port: 8443
        }),
    );
}
