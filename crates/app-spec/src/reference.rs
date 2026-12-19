// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::schedule::is_blank;

/// Something an app depends on, and what it gives to the app.
pub(crate) struct Dependency {
    pub name: &'static str,
    pub outputs: &'static [&'static str],
}

const DEPENDENCIES: [Dependency; 4] = [
    Dependency {
        name: "postgres",
        outputs: &[
            "url",
            "directUrl",
            "host",
            "port",
            "database",
            "user",
            "password",
        ],
    },
    Dependency {
        name: "redis",
        outputs: &["url", "host", "port", "password"],
    },
    Dependency {
        name: "objectStorage",
        outputs: &["endpoint", "region", "accessKeyId", "secretAccessKey"],
    },
    Dependency {
        name: "smtp",
        outputs: &["host", "port", "user", "password", "from", "secure"],
    },
];

/// The outputs that nobody else may see. An address is one of them, because it has the password inside.
pub(crate) const SECRET_OUTPUTS: [&str; 5] = [
    "url",
    "directUrl",
    "password",
    "accessKeyId",
    "secretAccessKey",
];

/// Where a value comes from.
#[derive(Clone, Copy)]
pub(crate) enum Reference<'a> {
    Address,
    Commit,
    Component(&'a str),
    Need(&'a str),
    Setting(&'a str),
    Output(&'static Dependency, &'a str),
}

fn is_name(text: &str) -> bool {
    let allowed = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
    text.len() <= 32
        && text.starts_with(|first: char| first.is_ascii_lowercase())
        && text.bytes().all(allowed)
        && !text.ends_with('-')
}

fn is_name_of_setting(text: &str) -> bool {
    let allowed = |byte: u8| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_';
    (1..=128).contains(&text.len())
        && text.bytes().all(allowed)
        && !text.starts_with(|first: char| first.is_ascii_digit())
}

/// Read a reference such as `deps.postgres.url`.
fn read(text: &str) -> Option<Reference<'_>> {
    let mut steps = text.splitn(3, '.');
    let (first, second, last) = (steps.next()?, steps.next()?, steps.next());
    match (first, second, last) {
        ("domains", "primary", Some("url" | "host")) => Some(Reference::Address),
        ("build", "commitSha", None) => Some(Reference::Commit),
        ("components", name, Some("internalUrl")) if is_name(name) => {
            Some(Reference::Component(name))
        }
        ("env", name, None) if is_name_of_setting(name) => Some(Reference::Setting(name)),
        ("platform", "smtp", Some(output)) => {
            let smtp = DEPENDENCIES.iter().find(|one| one.name == "smtp")?;
            let known = smtp.outputs.contains(&output);
            known.then_some(Reference::Output(smtp, output))
        }
        ("deps", name, Some(output)) => {
            let correct = match output.strip_prefix("bucket.") {
                Some(bucket) => is_name(bucket),
                None => {
                    output.starts_with(|first: char| first.is_ascii_alphabetic())
                        && output.bytes().all(|byte| byte.is_ascii_alphanumeric())
                }
            };
            let of = DEPENDENCIES.iter().find(|one| one.name == name)?;
            correct.then_some(Reference::Output(of, output))
        }
        _ => None,
    }
}

/// Read what stands between `${` and `}`. This form came with version 2. Blanks in it are a mistake.
fn read_new(text: &str) -> Option<Reference<'_>> {
    if text == "app.url" {
        return Some(Reference::Address);
    }
    let name = text.strip_prefix("needs.")?.strip_suffix(".url")?;
    is_name(name).then_some(Reference::Need(name))
}

/// The reference in the field `from`. `None` when it is none.
pub(crate) fn reference_in(from: &str, version: u32) -> Option<Reference<'_>> {
    let text = from.trim_matches(is_blank);
    let inner = text
        .strip_prefix("${")
        .and_then(|text| text.strip_suffix('}'));
    if let (true, Some(inner)) = (version > 1, inner) {
        return read_new(inner);
    }
    read(text).filter(|found| !matches!(found, Reference::Setting(_)))
}

/// What follows the next opening of a reference, and whether it has the form of version 2.
fn next_opening(template: &str, version: u32) -> Option<(&str, bool)> {
    let pairs = template.as_bytes().windows(2).enumerate();
    pairs.into_iter().find_map(|(at, pair)| {
        let after = || template.get(at + 2..);
        match pair {
            b"{{" => Some((after()?, false)),
            b"${" if version > 1 => after()
                .filter(|after| {
                    let name = after.trim_start_matches(is_blank);
                    name.starts_with("app.") || name.starts_with("needs.")
                })
                .map(|after| (after, true)),
            _ => None,
        }
    })
}

/// The references in a template, in their order, and `None` for each one that is none. Everything else
/// is plain text, also a `$` that starts no reference, because other programs use it too.
pub(crate) fn references_in(template: &str, version: u32) -> Vec<Option<Reference<'_>>> {
    let mut found = Vec::new();
    let mut rest = template;
    while let Some((after, is_new)) = next_opening(rest, version) {
        let Some((text, tail)) = after.split_once(if is_new { "}" } else { "}}" }) else {
            found.push(None);
            break;
        };
        found.push(if is_new {
            read_new(text)
        } else {
            read(text.trim_matches(is_blank))
        });
        rest = tail;
    }
    found
}
