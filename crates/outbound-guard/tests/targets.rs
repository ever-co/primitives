// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_outbound_guard::*;
use serde::Deserialize;
use std::net::IpAddr;
use std::task::{Context, Poll, Waker};

type Failure = Box<dyn std::error::Error>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Vectors {
    addresses: Vec<Literal>,
    targets: Vec<Target>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Literal {
    address: String,
    family: Option<u8>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Answer {
    address: String,
    family: u8,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Target {
    raw: String,
    options: Options,
    answers: Vec<Answer>,
    lookup: Option<String>,
    code: Option<String>,
}
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct Options {
    allow_http: bool,
    allowed_ports: Option<Vec<u16>>,
}

fn cases() -> Result<Vectors, Failure> {
    Ok(serde_json::from_str(include_str!(
        "../../../spec/outbound-guard/vectors/targets.json"
    ))?)
}
fn family(input: u8) -> Result<AddressFamily, Failure> {
    match input {
        4 => Ok(AddressFamily::V4),
        6 => Ok(AddressFamily::V6),
        _ => Err("invalid fixture family".into()),
    }
}
fn immediate<T>(future: impl Future<Output = T>) -> Result<T, Failure> {
    let mut pinned = std::pin::pin!(future);
    match pinned
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(value) => Ok(value),
        Poll::Pending => Err("unexpected suspension from offline fixture".into()),
    }
}

#[test]
fn shared_addresses() -> Result<(), Failure> {
    let rows = cases()?.addresses;
    assert_eq!(rows.len(), 63);
    for row in rows {
        assert_eq!(
            public_address_family(&row.address),
            row.family.map(family).transpose()?
        );
        assert_eq!(is_public_address(&row.address), row.family.is_some());
    }
    Ok(())
}

#[test]
fn shared_targets() -> Result<(), Failure> {
    let rows = cases()?.targets;
    assert_eq!(rows.len(), 52);
    for (i, row) in rows.into_iter().enumerate() {
        let mut lookup = None;
        let policy = OutboundPolicy {
            allow_http: row.options.allow_http,
            allowed_ports: row.options.allowed_ports.as_deref(),
        };
        let mut answers = Vec::new();
        for entry in row.answers {
            answers.push(ResolvedAddress {
                address: entry.address,
                family: family(entry.family)?,
            });
        }
        let result = immediate(resolve_outbound_target(
            &row.raw,
            |name| {
                lookup = Some(name);
                std::future::ready(Ok(answers.clone()))
            },
            policy,
        ))?;
        assert_eq!(lookup, row.lookup, "lookup {i}");
        assert_eq!(
            result.as_ref().err().map(|error| error.code()),
            row.code.as_deref(),
            "decision {i}"
        );
        if let Ok(allowed) = result {
            let url = url::Url::parse(&row.raw)?;
            assert_eq!(allowed.url(), url.as_str());
            assert_eq!(Some(allowed.port()), url.port_or_known_default());
            if let Some(name) = lookup {
                assert_eq!(name, allowed.hostname());
                assert_eq!(
                    allowed.addresses(),
                    answers
                        .iter()
                        .map(|a| a.address.parse::<IpAddr>())
                        .collect::<Result<Vec<_>, _>>()?
                );
            } else {
                assert_eq!(
                    allowed.hostname(),
                    url.host_str()
                        .ok_or("missing host")?
                        .trim_matches(['[', ']'])
                );
                assert_eq!(allowed.addresses(), [allowed.hostname().parse::<IpAddr>()?]);
            }
        }
    }
    Ok(())
}

#[test]
fn fail_closed_on_resolver_error() -> Result<(), Failure> {
    let decision = immediate(resolve_outbound_target(
        "https://shop.example.org/",
        |_| std::future::ready(Err(ResolutionFailed)),
        OutboundPolicy::default(),
    ))?;
    assert_eq!(decision.err(), Some(OutboundRefusal::ResolutionFailed));
    Ok(())
}
