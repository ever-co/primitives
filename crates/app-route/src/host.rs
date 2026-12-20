// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

fn valid_port(port: &str) -> bool {
    !port.starts_with('0')
        && port.bytes().all(|b| b.is_ascii_digit())
        && port.parse::<u16>().is_ok()
}

fn valid_label(label: &str) -> bool {
    (1..=63).contains(&label.len())
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Reduce a host to the form used for an exact lookup: lower case, without port and without one
/// trailing dot. `None` means that the value can name no app. A bracketed address never does.
#[must_use]
pub fn normalize_host(raw: &str) -> Option<String> {
    let name = match raw.split_once(':') {
        Some((name, port)) if valid_port(port) => name,
        Some(_) => return None,
        None => raw,
    };
    let host = name.strip_suffix('.').unwrap_or(name).to_ascii_lowercase();
    (host.len() <= 253 && host.split('.').all(valid_label)).then_some(host)
}
