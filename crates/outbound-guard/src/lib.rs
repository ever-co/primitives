// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use std::fmt;
use std::future::Future;
use std::net::IpAddr;
use url::{Host, Url};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AddressFamily {
    V4,
    V6,
}

fn public_v4(a: u8, b: u8, c: u8) -> bool {
    if a == 0 || a == 10 || a == 127 || a >= 224 {
        return false;
    }
    if a == 100 && (64..128).contains(&b) {
        return false;
    }
    if a == 169 && b == 254 {
        return false;
    }
    if a == 172 && (16..32).contains(&b) {
        return false;
    }
    if a == 192 && (b == 168 || (b == 0 && (c == 0 || c == 2)) || (b == 88 && c == 99)) {
        return false;
    }
    if a == 198 && (b == 18 || b == 19 || (b == 51 && c == 100)) {
        return false;
    }
    !(a == 203 && b == 0 && c == 113)
}

fn embedded(high: u16, low: u16) -> bool {
    public_v4((high >> 8) as u8, (high & 0xff) as u8, (low >> 8) as u8)
}

fn public_v6(groups: [u16; 8]) -> bool {
    let first = groups[0];
    let second = groups[1];

    if groups[0..5].iter().all(|&n| n == 0) && groups[5] == 0xffff {
        return embedded(groups[6], groups[7]);
    }

    if first == 0x2002 {
        return embedded(second, groups[2]);
    }

    if (first & 0xe000) != 0x2000 {
        return false;
    }

    if first == 0x2001 && (second <= 0x01ff || second == 0x0db8) {
        return false;
    }

    !(first == 0x3fff && second < 0x1000)
}

fn eligible(ip: IpAddr) -> Option<AddressFamily> {
    match ip {
        IpAddr::V4(v4) => {
            let [a, b, c, _] = v4.octets();
            public_v4(a, b, c).then_some(AddressFamily::V4)
        }
        IpAddr::V6(v6) => public_v6(v6.segments()).then_some(AddressFamily::V6),
    }
}

/// Check an unbracketed resolver answer without hostname or URL coercions.
#[must_use]
pub fn public_address_family(input: &str) -> Option<AddressFamily> {
    eligible(input.parse().ok()?)
}

#[must_use]
pub fn is_public_address(input: &str) -> bool {
    public_address_family(input).is_some()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OutboundRefusal {
    InvalidUrl,
    UnsupportedScheme,
    Credentials,
    PortRefused,
    HostRefused,
    AddressRefused,
    ResolutionFailed,
}

impl OutboundRefusal {
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::InvalidUrl => "INVALID_URL",
            Self::UnsupportedScheme => "UNSUPPORTED_SCHEME",
            Self::Credentials => "CREDENTIALS",
            Self::PortRefused => "PORT_REFUSED",
            Self::HostRefused => "HOST_REFUSED",
            Self::AddressRefused => "ADDRESS_REFUSED",
            Self::ResolutionFailed => "RESOLUTION_FAILED",
        }
    }
}

impl fmt::Display for OutboundRefusal {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}
impl std::error::Error for OutboundRefusal {}

#[derive(Clone, Copy, Debug, Default)]
pub struct OutboundPolicy<'a> {
    pub allow_http: bool,
    pub allowed_ports: Option<&'a [u16]>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedAddress {
    pub address: String,
    pub family: AddressFamily,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ResolutionFailed;

/// A connection plan. Only the host can enforce its use in an HTTP transport.
#[derive(Clone, Eq, PartialEq)]
pub struct ApprovedTarget {
    url: String,
    hostname: String,
    port: u16,
    addresses: Vec<IpAddr>,
}
impl ApprovedTarget {
    #[must_use]
    pub fn url(&self) -> &str {
        &self.url
    }
    #[must_use]
    pub fn hostname(&self) -> &str {
        &self.hostname
    }
    #[must_use]
    pub fn port(&self) -> u16 {
        self.port
    }
    #[must_use]
    pub fn addresses(&self) -> &[IpAddr] {
        &self.addresses
    }
}

fn public_name(host: &str) -> bool {
    const INTERNAL: &[&str] = &[
        "localhost",
        "local",
        "localdomain",
        "internal",
        "intranet",
        "private",
        "lan",
        "home",
        "corp",
        "svc",
        "arpa",
        "test",
        "example",
        "invalid",
        "onion",
    ];
    let Some((_, suffix)) = host.rsplit_once('.') else {
        return false;
    };
    if host.len() > 253
        || INTERNAL.contains(&suffix)
        || matches!(host, "metadata.goog" | "kubernetes.default")
    {
        return false;
    }
    host.split('.').all(|part| {
        !part.is_empty()
            && part.len() <= 63
            && !part.starts_with('-')
            && !part.ends_with('-')
            && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    })
}

/// Resolve a single attempt. A literal host never invokes the resolver.
pub async fn resolve_outbound_target<F, Fut>(
    raw: &str,
    resolve: F,
    policy: OutboundPolicy<'_>,
) -> Result<ApprovedTarget, OutboundRefusal>
where
    F: FnOnce(String) -> Fut,
    Fut: Future<Output = Result<Vec<ResolvedAddress>, ResolutionFailed>>,
{
    use OutboundRefusal::{
        AddressRefused, Credentials, HostRefused, InvalidUrl, PortRefused, UnsupportedScheme,
    };
    let (scheme, rest) = raw.split_once("://").ok_or(InvalidUrl)?;
    let authority = rest.split(['/', '?', '#']).next().ok_or(InvalidUrl)?;
    if authority.is_empty()
        || scheme.contains(['/', '?', '#', ':'])
        || raw
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || c == '\\' || c == '\u{feff}')
    {
        return Err(InvalidUrl);
    }
    let url = Url::parse(raw).map_err(|_| InvalidUrl)?;
    let standard = match url.scheme() {
        "https" => 443,
        "http" if policy.allow_http => 80,
        _ => return Err(UnsupportedScheme),
    };
    if authority.contains('@') || !url.username().is_empty() || url.password().is_some() {
        return Err(Credentials);
    }
    let port = url.port().unwrap_or(standard);
    if port == 0
        || !policy
            .allowed_ports
            .map_or(port == standard, |list| list.contains(&port))
    {
        return Err(PortRefused);
    }
    let host = url.host().ok_or(HostRefused)?;
    let (hostname, addresses) = match host {
        Host::Domain(name) => {
            let name = name.strip_suffix('.').unwrap_or(name);
            if !public_name(name) {
                return Err(HostRefused);
            }
            let answers = resolve(name.to_owned())
                .await
                .map_err(|_| OutboundRefusal::ResolutionFailed)?;
            if answers.is_empty() {
                return Err(OutboundRefusal::ResolutionFailed);
            }
            let mut validated = Vec::with_capacity(answers.len());
            for entry in answers {
                let ip = entry
                    .address
                    .parse::<IpAddr>()
                    .map_err(|_| AddressRefused)?;
                if eligible(ip) != Some(entry.family) {
                    return Err(AddressRefused);
                }
                validated.push(ip);
            }
            (name.to_owned(), validated)
        }
        Host::Ipv4(v4) => literal(IpAddr::V4(v4), &url)?,
        Host::Ipv6(v6) => literal(IpAddr::V6(v6), &url)?,
    };
    Ok(ApprovedTarget {
        url: url.into(),
        hostname,
        port,
        addresses,
    })
}
fn literal(ip: IpAddr, url: &Url) -> Result<(String, Vec<IpAddr>), OutboundRefusal> {
    eligible(ip).ok_or(OutboundRefusal::AddressRefused)?;
    let name = url
        .host_str()
        .ok_or(OutboundRefusal::HostRefused)?
        .trim_matches(['[', ']']);
    Ok((name.to_owned(), vec![ip]))
}
