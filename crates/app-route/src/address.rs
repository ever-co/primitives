// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::headers::trim;
use std::net::IpAddr;

/// The programs in front of the gateway whose forwarding header is believed.
#[derive(Clone, Copy, Debug, Default)]
pub struct TrustedEntry<'a> {
    /// Addresses, or ranges such as `10.0.0.0/8`. A range in a wrong form is ignored.
    pub ranges: &'a [&'a str],
    /// Believe a peer without an address, on a local socket that only the entry can open.
    pub local_socket: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Peer<'a> {
    Address(&'a str),
    LocalSocket,
}

fn parse(text: &str) -> Option<IpAddr> {
    text.parse()
        .ok()
        .map(|address: IpAddr| address.to_canonical())
}

struct Range {
    address: IpAddr,
    bits: u32,
}

impl Range {
    fn parse(text: &str) -> Option<Self> {
        let (written, length) = match text.split_once('/') {
            Some((written, length)) => (written, Some(length)),
            None => (text, None),
        };
        let address = parse(written)?;
        let long = written.contains(':');
        let most = if long { 128 } else { 32 };
        let mut bits: u32 = match length {
            Some(length) if length.starts_with(['0', '+']) => return None,
            Some(length) => length.parse().ok().filter(|bits| *bits <= most)?,
            None => most,
        };
        if long && address.is_ipv4() {
            // The whole of IPv4 in its mapped form names everybody as well.
            bits = bits.checked_sub(96).filter(|bits| *bits > 0)?;
        }
        Some(Self { address, bits })
    }

    fn contains(&self, other: IpAddr) -> bool {
        match (self.address, other) {
            (IpAddr::V4(a), IpAddr::V4(b)) => (a.to_bits() ^ b.to_bits()) >> (32 - self.bits) == 0,
            (IpAddr::V6(a), IpAddr::V6(b)) => (a.to_bits() ^ b.to_bits()) >> (128 - self.bits) == 0,
            _ => false,
        }
    }
}

/// Check one entry of `TrustedEntry::ranges` at configuration time. A range that covers everybody is
/// refused.
#[must_use]
pub fn is_address_range(text: &str) -> bool {
    Range::parse(text).is_some()
}

/// Read one address, also with a port or in brackets.
fn forwarded(text: &str) -> Option<IpAddr> {
    let port =
        |text: &str| (1..=5).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit());
    if let Some(rest) = text.strip_prefix('[') {
        let (address, tail) = rest.split_once(']')?;
        let fits = tail.is_empty() || tail.strip_prefix(':').is_some_and(port);
        return parse(address).filter(|_| fits && address.contains(':'));
    }
    match text.split_once(':') {
        Some((address, tail)) if address.contains('.') && port(tail) => parse(address),
        _ => parse(text),
    }
}

/// Name the one address a request came from: the peer, or the last address that a trusted entry
/// added to `X-Forwarded-For`. A header from any other peer is never believed. `None` means that no
/// address is known.
#[must_use]
pub fn caller_address(
    peer: Peer<'_>,
    forwarded_for: &[&str],
    entry: &TrustedEntry<'_>,
) -> Option<IpAddr> {
    let direct = match peer {
        Peer::Address(text) => Some(parse(text.split('%').next().unwrap_or(text))?),
        Peer::LocalSocket => None,
    };
    let trusted = direct.map_or(entry.local_socket, |address| {
        let ranges = entry.ranges.iter();
        ranges
            .filter_map(|range| Range::parse(range))
            .any(|range| range.contains(address))
    });
    let added = || {
        let last = forwarded_for.last()?.rsplit(',').next()?;
        forwarded(trim(last))
    };
    trusted.then(added).flatten().or(direct)
}
