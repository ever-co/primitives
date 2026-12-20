// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::archive::ArchiveFacts;
use crate::json::write_sorted_json;
use crate::paths::{PackageIssue, PackageReason};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PackageForm {
    Container,
    Static,
    Worker,
}

impl PackageForm {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Container => "container",
            Self::Static => "static",
            Self::Worker => "worker",
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MigrationPhase {
    /// It takes something away that the release before may still use.
    Contract,
    Expand,
}

/// How a value has to be written where its mark stands.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MarkContext {
    Html,
    Json,
    Plain,
    Script,
}

/// A finding that a person has looked at.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ClearedFinding {
    pub digest: String,
    pub reason: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PackageBuild {
    pub strategy: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adapter: Option<String>,
    /// The same source gives the same package.
    pub repeatable: bool,
    /// Sorted by digest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cleared: Option<Vec<ClearedFinding>>,
}

/// A file that holds the place of a value which differs per installation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PackageMark {
    pub name: String,
    /// `worker/` or `assets/` and the path in that archive.
    pub file: String,
    pub context: MarkContext,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AssetFacts {
    pub path: String,
    pub size: usize,
    pub digest: String,
    #[serde(rename = "type")]
    pub media_type: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MigrationFacts {
    pub path: String,
    pub size: usize,
    pub digest: String,
    pub phase: MigrationPhase,
}

/// The facts of an archive with the facts of each file in it.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FileList<T> {
    pub bytes: usize,
    pub files: Vec<T>,
}

/// The configuration of a package. Its digest covers everything else.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PackageConfig {
    pub name: String,
    pub version: String,
    pub form: PackageForm,
    /// Digest of the document that describes the app.
    pub spec: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    pub build: PackageBuild,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub marks: Option<Vec<PackageMark>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worker: Option<ArchiveFacts>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assets: Option<FileList<AssetFacts>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub migrations: Option<FileList<MigrationFacts>>,
    /// Digest of the container image.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
}

pub(crate) fn write_config(config: &PackageConfig) -> Option<Vec<u8>> {
    write_sorted_json(&serde_json::to_value(config).ok()?)
}

/// Read a configuration only if it has its one form and no field that this version does not know.
pub(crate) fn read_config(bytes: &[u8]) -> Option<PackageConfig> {
    let config = serde_json::from_slice(bytes).ok()?;
    (write_config(&config)? == bytes).then_some(config)
}

const fn lower_hex(byte: u8) -> bool {
    matches!(byte, b'0'..=b'9' | b'a'..=b'f')
}

pub(crate) fn is_digest(value: &str) -> bool {
    let digits = value.strip_prefix("sha256:").unwrap_or_default();
    digits.len() == 64 && digits.bytes().all(lower_hex)
}

/// One character that `first` accepts and then at most `more` that `rest` accepts.
fn is_word(value: &str, first: fn(u8) -> bool, rest: fn(u8) -> bool, more: usize) -> bool {
    value.len() <= more + 1
        && value.bytes().next().is_some_and(first)
        && value.bytes().skip(1).all(rest)
}

fn is_name(value: &str) -> bool {
    let first = |b: u8| b.is_ascii_lowercase();
    let rest = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
    is_word(value, first, rest, 31) && !value.ends_with('-')
}

fn is_type(value: &str) -> bool {
    let first = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit();
    let rest = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b".+-".contains(&b);
    let name = value.strip_suffix("; charset=utf-8").unwrap_or(value);
    value.len() <= 127
        && name
            .split_once('/')
            .is_some_and(|(a, b)| is_word(a, first, rest, 127) && is_word(b, first, rest, 127))
}

fn is_reason(value: &str) -> bool {
    !value.is_empty() && value.chars().count() <= 500 && !value.chars().any(char::is_control)
}

fn is_build(build: &PackageBuild) -> bool {
    let strategy = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
    let scoped = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'@';
    let adapter = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b"@._/-".contains(&b);
    is_word(&build.strategy, |b| b.is_ascii_lowercase(), strategy, 63)
        && build
            .adapter
            .as_deref()
            .is_none_or(|name| is_word(name, scoped, adapter, 127))
        && build.cleared.as_ref().is_none_or(|list| {
            !list.is_empty()
                && list.is_sorted_by(|a, b| a.digest < b.digest)
                && list
                    .iter()
                    .all(|found| is_digest(&found.digest) && is_reason(&found.reason))
        })
}

/// The order of marks: by name, then by file, in UTF-16 code units as in sorted JSON.
pub(crate) fn mark_order(a: &PackageMark, b: &PackageMark) -> std::cmp::Ordering {
    // A space sorts before every character of a name.
    let key = |mark: &PackageMark| format!("{} {}", mark.name, mark.file);
    key(a).encode_utf16().cmp(key(b).encode_utf16())
}

fn are_marks(marks: &[PackageMark]) -> bool {
    let name = |b: u8| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_';
    !marks.is_empty()
        && marks.is_sorted_by(|a, b| mark_order(a, b).is_lt())
        && marks
            .iter()
            .all(|mark| is_word(&mark.name, |b| b.is_ascii_uppercase(), name, 127))
}

fn is_version(value: &str) -> bool {
    let rest = |b: u8| b.is_ascii_alphanumeric() || b"._+-".contains(&b);
    is_word(value, |b| b.is_ascii_alphanumeric(), rest, 127)
}

fn is_migration(path: &str) -> bool {
    path.split_once('/')
        .is_some_and(|(database, file)| is_name(database) && !file.is_empty())
}

/// Check the values of a configuration that has the right fields.
pub(crate) fn config_issues(config: &PackageConfig) -> Vec<PackageIssue> {
    let assets = config.assets.as_ref();
    let migrations = config.migrations.as_ref();
    let commit = |value: &str| matches!(value.len(), 40 | 64) && value.bytes().all(lower_hex);
    let allowed = [
        (
            "assets",
            assets.is_none_or(|list| {
                !list.files.is_empty() && list.files.iter().all(|file| is_type(&file.media_type))
            }),
        ),
        ("build", is_build(&config.build)),
        ("commit", config.commit.as_deref().is_none_or(commit)),
        ("image", config.image.as_deref().is_none_or(is_digest)),
        ("marks", config.marks.as_deref().is_none_or(are_marks)),
        (
            "migrations",
            migrations.is_none_or(|list| !list.files.is_empty()),
        ),
        ("name", is_name(&config.name)),
        ("spec", is_digest(&config.spec)),
        ("version", is_version(&config.version)),
        ("worker", config.worker.is_none_or(|facts| facts.files > 0)),
    ];
    let has = |part| match part {
        "assets" => config.assets.is_some(),
        "image" => config.image.is_some(),
        _ => config.worker.is_some(),
    };
    let (needed, foreign): (_, &[_]) = match config.form {
        PackageForm::Container => ("image", &["assets", "worker"]),
        PackageForm::Static => ("assets", &["image", "worker"]),
        PackageForm::Worker => ("worker", &["image"]),
    };
    let wrong = allowed.iter().filter(|(_, fine)| !fine);
    let mut issues: Vec<_> = wrong
        .map(|(key, _)| PackageIssue::new(PackageReason::ValueForm, key))
        .collect();
    if !has(needed) {
        issues.push(PackageIssue::new(PackageReason::PartMissing, needed));
    }
    let foreign = foreign.iter().filter(|part| has(part));
    issues.extend(foreign.map(|part| PackageIssue::new(PackageReason::PartForbidden, part)));
    let paths = migrations.iter().flat_map(|list| &list.files);
    let lost = paths.filter(|file| !is_migration(&file.path));
    issues.extend(lost.map(|file| {
        let path = format!("migrations/{}", file.path);
        PackageIssue::new(PackageReason::MigrationPath, &path)
    }));
    issues
}
