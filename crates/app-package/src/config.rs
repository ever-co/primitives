// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::archive::ArchiveFacts;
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

const fn lower_hex(byte: u8) -> bool {
    matches!(byte, b'0'..=b'9' | b'a'..=b'f')
}

pub(crate) fn is_digest(value: &str) -> bool {
    let digits = value.strip_prefix("sha256:").unwrap_or_default();
    digits.len() == 64 && digits.bytes().all(lower_hex)
}
