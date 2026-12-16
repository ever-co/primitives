// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use ever_errors::{DomainError, InvalidError};
use std::{collections::BTreeSet, fmt};

pub const IF_MATCH_HEADER: &str = "if-match";
pub const MAX_VERSION: u64 = 9_007_199_254_740_991;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VersionError {
    Invalid,
    Exhausted,
}
impl VersionError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Invalid => "VERSION_INVALID",
            Self::Exhausted => "VERSION_EXHAUSTED",
        }
    }
}
impl fmt::Display for VersionError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::Invalid => "Expected a positive safe integer.",
            Self::Exhausted => "The next version is outside the safe integer range.",
        })
    }
}
impl std::error::Error for VersionError {}
impl TryFrom<VersionError> for DomainError {
    type Error = InvalidError;
    fn try_from(error: VersionError) -> Result<Self, Self::Error> {
        Self::new(error.code(), error.to_string(), Default::default())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Ord, PartialOrd)]
pub struct Version(u64);
impl Version {
    pub fn new(value: u64) -> Result<Self, VersionError> {
        if (1..=MAX_VERSION).contains(&value) {
            Ok(Self(value))
        } else {
            Err(VersionError::Invalid)
        }
    }
    pub const fn get(self) -> u64 {
        self.0
    }
    pub fn entity_tag(self) -> String {
        format!("\"{}\"", self.0)
    }
}
/// Check before executing the write. A zero legacy revision starts at one.
pub fn bump_version(current: u64) -> Result<Version, VersionError> {
    if current >= MAX_VERSION {
        return Err(VersionError::Exhausted);
    }
    Ok(Version(current + 1))
}

pub fn is_read_only_method(method: &str) -> bool {
    matches!(method.to_uppercase().as_str(), "GET" | "HEAD" | "OPTIONS")
}

fn trim(text: &str) -> &str {
    text.trim_matches(|c: char| c == '\u{feff}' || (c.is_whitespace() && c != '\u{85}'))
}
fn digits(text: &str) -> Option<Version> {
    if text.is_empty() || !text.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Version::new(text.parse().ok()?).ok()
}
pub fn parse_entity_version(value: &str) -> Option<Version> {
    digits(trim(value))
}
pub fn parse_entity_tag(value: &str) -> Option<Version> {
    let s = trim(value);
    let tag = s
        .strip_prefix("W/")
        .or_else(|| s.strip_prefix("w/"))
        .map_or(s, trim);
    digits(
        tag.strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .unwrap_or(tag),
    )
}

/// An empty internal list represents a wildcard. An explicit list must be nonempty.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Expectation(Vec<Version>);
impl Expectation {
    pub fn any() -> Self {
        Self(Vec::new())
    }
    pub fn one_of(items: impl IntoIterator<Item = Version>) -> Result<Self, VersionError> {
        let mut seen = BTreeSet::new();
        let ordered: Vec<_> = items.into_iter().filter(|v| seen.insert(*v)).collect();
        if ordered.is_empty() {
            return Err(VersionError::Invalid);
        }
        Ok(Self(ordered))
    }
    pub fn wildcard(&self) -> bool {
        self.0.is_empty()
    }
    pub fn versions(&self) -> &[Version] {
        &self.0
    }
    pub fn matches(&self, actual: Version) -> bool {
        self.wildcard() || self.0.contains(&actual)
    }
    /// Resolve once. For a stale list, return a predicate from the original client intent.
    pub async fn resolve<F, Fut, E>(&self, read: F) -> Result<Option<Version>, E>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<Option<Version>, E>>,
    {
        if let [only] = self.versions() {
            return Ok(Some(*only));
        }
        let Some(actual) = read().await? else {
            return Ok(None);
        };
        if self.matches(actual) {
            Ok(Some(actual))
        } else {
            Ok(self.0.first().copied())
        }
    }
}

pub fn parse_if_match(header: Option<&str>) -> Result<Option<Expectation>, VersionError> {
    match header.map(trim) {
        None | Some("") => Ok(None),
        Some("*") => Ok(Some(Expectation::any())),
        Some(raw) => {
            let items = raw
                .split(',')
                .map(parse_entity_tag)
                .collect::<Option<Vec<_>>>()
                .ok_or(VersionError::Invalid)?;
            Expectation::one_of(items).map(Some)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Precondition {
    Skip,
    Require,
    Invalid,
    NotFound,
    Proceed {
        expected: Option<Version>,
        expectation: Expectation,
    },
    Conflict {
        expected: Version,
        actual: Version,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Read,
    OptionalWrite,
    RequiredWrite,
}

/// A preflight result does not replace a conditional update.
pub fn evaluate_precondition(
    operation: Operation,
    header: Option<&str>,
    exists: bool,
    current: Option<Version>,
) -> Precondition {
    if operation == Operation::Read {
        return Precondition::Skip;
    }
    let expectation = match parse_if_match(header) {
        Ok(Some(e)) => e,
        Ok(None) if operation == Operation::OptionalWrite => return Precondition::Skip,
        Ok(None) => return Precondition::Require,
        Err(_) => return Precondition::Invalid,
    };
    if !exists {
        return Precondition::NotFound;
    }
    let first = expectation.0.first().copied();
    let Some(actual) = current else {
        return Precondition::Proceed {
            expected: first,
            expectation,
        };
    };
    if let Some(expected) = first {
        if !expectation.matches(actual) {
            return Precondition::Conflict { expected, actual };
        }
        return Precondition::Proceed {
            expected: Some(actual),
            expectation: Expectation(vec![actual]),
        };
    }
    Precondition::Proceed {
        expected: Some(actual),
        expectation,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriteOutcome {
    Written(Version),
    Missing,
    Conflict {
        expected: u64,
        actual: Option<Version>,
    },
}

pub fn evaluate_write(
    affected: u64,
    expected: u64,
    exists: bool,
    actual: Option<Version>,
) -> Result<WriteOutcome, VersionError> {
    if affected > 0 {
        return bump_version(expected).map(WriteOutcome::Written);
    }
    if !exists {
        return Ok(WriteOutcome::Missing);
    }
    Ok(WriteOutcome::Conflict { expected, actual })
}
