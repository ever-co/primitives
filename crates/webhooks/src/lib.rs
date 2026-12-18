// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use ever_outbound_guard::public_address_family;
use std::fmt;
use std::net::{IpAddr, Ipv4Addr};
use url::{Host, Url};

/// The longest URL an endpoint may have.
pub const MAX_URL_LEN: usize = 2_048;

/// The ports a registered endpoint may use, outside the development door.
pub const ENDPOINT_PORTS: [u16; 2] = [443, 8_443];

/// Why a webhook target was refused.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refusal {
    /// Longer than [`MAX_URL_LEN`].
    UrlTooLong,
    /// Not an absolute URL, no host, or a fragment at registration.
    InvalidUrl,
    /// Not `https` (plain `http` only through the development door).
    InsecureUrl,
    /// A port outside [`ENDPOINT_PORTS`] at registration.
    PortNotAllowed,
    /// The URL carries user info.
    Credentials,
    /// The address is not public unicast, and not loopback through the door.
    AddressRefused,
}

impl Refusal {
    /// The wire code. Every code except `URL_TOO_LONG`, `INSECURE_URL` and `PORT_NOT_ALLOWED` is the
    /// code `ever-outbound-guard` already uses for the same judgement.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::UrlTooLong => "URL_TOO_LONG",
            Self::InvalidUrl => "INVALID_URL",
            Self::InsecureUrl => "INSECURE_URL",
            Self::PortNotAllowed => "PORT_NOT_ALLOWED",
            Self::Credentials => "CREDENTIALS",
            Self::AddressRefused => "ADDRESS_REFUSED",
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for Refusal {}

/// What a URL must be resolved to before it is accepted: the host name to resolve (`None` when the
/// URL names an address), and the port.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Target {
    /// The host name to resolve, `None` when the URL names an address.
    pub host: Option<String>,
    /// The port.
    pub port: u16,
}

/// Whether an address is a loopback address: `127.0.0.0/8`, `::1`, or either carried inside an IPv6
/// literal (`::1`, `::7f00:1`, `::ffff:127.0.0.1`, `::ffff:0:7f00:1`).
///
/// The development door is the only place a loopback address is admitted; `ever-outbound-guard`
/// refuses every one of them.
#[must_use]
pub fn is_loopback_address(input: &str) -> bool {
    input.parse::<IpAddr>().is_ok_and(is_loopback)
}

fn is_loopback(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_loopback(),
        IpAddr::V6(v6) => {
            if v6.is_loopback() {
                return true;
            }
            let segments = v6.segments();
            let embedded = Ipv4Addr::new(
                (segments[6] >> 8) as u8,
                (segments[6] & 0xff) as u8,
                (segments[7] >> 8) as u8,
                (segments[7] & 0xff) as u8,
            );
            // IPv4-compatible (::x.y.z.w), IPv4-mapped (::ffff:x.y.z.w) and IPv4-translated
            // (::ffff:0:x.y.z.w), exactly the three the platform treats as loopback.
            (segments[..6] == [0, 0, 0, 0, 0, 0]
                || segments[..6] == [0, 0, 0, 0, 0, 0xff_ff]
                || segments[..6] == [0, 0, 0, 0, 0xff_ff, 0])
                && embedded.is_loopback()
        }
    }
}

/// A target as it must be registered: `https` (plain `http` only through the door), a port of
/// [`ENDPOINT_PORTS`] (any port through the door), no user info, no fragment, at most
/// [`MAX_URL_LEN`] characters, and an IP literal only when public (or loopback through the door).
///
/// The host name itself is judged when it is resolved, by
/// `ever_outbound_guard::resolve_outbound_target`; this function never resolves anything.
///
/// # Errors
/// [`Refusal`] naming the first rule that failed.
pub fn registration_target(raw: &str, door: bool) -> Result<Target, Refusal> {
    shape(raw, door, true)
}

/// A target as it must still be when a delivery is attempted: the same rules without the
/// registration-only ones (any port is allowed, a fragment is part of the URL to fetch).
///
/// # Errors
/// [`Refusal`] naming the first rule that failed.
pub fn delivery_target(raw: &str, door: bool) -> Result<Target, Refusal> {
    shape(raw, door, false)
}

fn shape(raw: &str, door: bool, registering: bool) -> Result<Target, Refusal> {
    if raw.len() > MAX_URL_LEN {
        return Err(Refusal::UrlTooLong);
    }
    let Ok(url) = Url::parse(raw) else {
        return Err(Refusal::InvalidUrl);
    };
    match url.scheme() {
        "https" => {}
        "http" if door => {}
        _ => return Err(Refusal::InsecureUrl),
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(Refusal::Credentials);
    }
    if registering && url.fragment().is_some() {
        return Err(Refusal::InvalidUrl);
    }
    let Some(port) = url.port_or_known_default() else {
        return Err(Refusal::InvalidUrl);
    };
    if registering && !door && !ENDPOINT_PORTS.contains(&port) {
        return Err(Refusal::PortNotAllowed);
    }
    // The `url` crate names a bracketed IPv6 host as a domain; strip the brackets and judge it as
    // the address it is.
    let literal = match url.host() {
        None => return Err(Refusal::InvalidUrl),
        Some(Host::Ipv4(ip)) => ip.to_string(),
        Some(Host::Ipv6(ip)) => ip.to_string(),
        Some(Host::Domain(name)) => match name
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            Some(inner) => inner.to_owned(),
            None => {
                return Ok(Target {
                    host: Some(name.to_owned()),
                    port,
                });
            }
        },
    };
    let Ok(address) = literal.parse::<IpAddr>() else {
        return Err(Refusal::InvalidUrl);
    };
    if public_address_family(&literal).is_none() && !(door && is_loopback(address)) {
        return Err(Refusal::AddressRefused);
    }
    Ok(Target { host: None, port })
}

/// The value of a header field among the pairs the host supplies, compared the way RFC 9110
/// section 5.1 compares field names: case-insensitive in ASCII, first match wins.
///
/// Header names belong to the delivery adapter; this crate never names one, so both twins can share
/// the casing rule without sharing a product's wire vocabulary.
#[must_use]
pub fn find_header<'a>(headers: &[(&'a str, &'a str)], wanted: &str) -> Option<&'a str> {
    let wanted = wanted.to_ascii_lowercase();
    headers
        .iter()
        .find(|(name, _)| name.to_ascii_lowercase() == wanted)
        .map(|(_, value)| *value)
}
