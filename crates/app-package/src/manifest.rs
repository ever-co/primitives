// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::config::{PackageConfig, PackageForm, is_digest};
use crate::json::write_sorted_json;
use crate::paths::{PackageIssue, PackageReason};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use std::fmt::Write as _;

const MANIFEST_TYPE: &str = "application/vnd.oci.image.manifest.v1+json";
const INDEX_TYPE: &str = "application/vnd.oci.image.index.v1+json";

/// The parts of a package in the order of its manifest.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum PartName {
    Config,
    Spec,
    Worker,
    Assets,
    Migrations,
    Tools,
}

impl PartName {
    pub const ALL: [Self; 6] = [
        Self::Config,
        Self::Spec,
        Self::Worker,
        Self::Assets,
        Self::Migrations,
        Self::Tools,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Config => "config",
            Self::Spec => "spec",
            Self::Worker => "worker",
            Self::Assets => "assets",
            Self::Migrations => "migrations",
            Self::Tools => "tools",
        }
    }

    #[must_use]
    pub const fn media_type(self) -> &'static str {
        match self {
            Self::Config => "application/vnd.ever.app.v1+json",
            Self::Spec => "application/vnd.ever.app.spec.v2+yaml",
            Self::Worker => "application/vnd.ever.app.worker.v1.tar",
            Self::Assets => "application/vnd.ever.app.assets.v1.tar",
            Self::Migrations => "application/vnd.ever.app.migrations.v1.tar",
            Self::Tools => "application/vnd.ever.app.tools.v1+json",
        }
    }
}

/// One stored part of a package, as a registry names it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackagePart {
    pub part: PartName,
    pub digest: String,
    pub size: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IndexEntry {
    pub form: PackageForm,
    pub digest: String,
    pub size: usize,
}

/// What names one package: the digest and size of its manifest, and its configuration.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageHead {
    pub digest: String,
    pub size: usize,
    pub config: PackageConfig,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WrittenIndex {
    pub digest: String,
    pub index: Vec<u8>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Stored {
    media_type: String,
    digest: String,
    size: usize,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Manifest {
    schema_version: u8,
    media_type: String,
    config: Stored,
    layers: Vec<Stored>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Annotations {
    #[serde(rename = "co.ever.app.form")]
    form: PackageForm,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Entry {
    media_type: String,
    digest: String,
    size: usize,
    annotations: Annotations,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Index {
    schema_version: u8,
    media_type: String,
    manifests: Vec<Entry>,
}

pub(crate) fn digest_of(bytes: &[u8]) -> String {
    let mut text = String::from("sha256:");
    for byte in Sha256::digest(bytes) {
        // Writing to a string cannot fail.
        let _ = write!(text, "{byte:02x}");
    }
    text
}

fn write<T: Serialize>(value: &T) -> Option<Vec<u8>> {
    write_sorted_json(&serde_json::to_value(value).ok()?)
}

/// Read JSON only if it is in its one form and has exactly the known fields.
fn read<T: DeserializeOwned + Serialize>(bytes: &[u8]) -> Option<T> {
    let value = serde_json::from_slice(bytes).ok()?;
    (write(&value)? == bytes).then_some(value)
}

pub(crate) fn write_manifest(config: &PackagePart, layers: &[PackagePart]) -> Option<Vec<u8>> {
    let stored = |part: &PackagePart| Stored {
        media_type: part.part.media_type().to_owned(),
        digest: part.digest.clone(),
        size: part.size,
    };
    write(&Manifest {
        schema_version: 2,
        media_type: MANIFEST_TYPE.to_owned(),
        config: stored(config),
        layers: layers.iter().map(stored).collect(),
    })
}

/// Check a manifest against its digest and list the parts to fetch, the configuration first.
pub fn read_manifest(digest: &str, manifest: &[u8]) -> Result<Vec<PackagePart>, PackageIssue> {
    if digest_of(manifest) != digest {
        return Err(PackageIssue::new(PackageReason::NotAsStated, "manifest"));
    }
    let wrong = || PackageIssue::new(PackageReason::JsonForm, "manifest");
    let value: Manifest = read(manifest).ok_or_else(wrong)?;
    if value.schema_version != 2 || value.media_type != MANIFEST_TYPE {
        return Err(wrong());
    }
    let stored = std::iter::once(value.config).chain(value.layers);
    let parts = stored.map(|stored| {
        let mut names = PartName::ALL.into_iter();
        let part = names.find(|part| part.media_type() == stored.media_type)?;
        is_digest(&stored.digest).then_some(PackagePart {
            part,
            digest: stored.digest,
            size: stored.size,
        })
    });
    let parts: Vec<_> = parts.collect::<Option<_>>().ok_or_else(wrong)?;
    // The first two parts are always there. All others stand in their order and at most once.
    let names: Vec<_> = parts.iter().map(|part| part.part).collect();
    if names.starts_with(&[PartName::Config, PartName::Spec]) && names.is_sorted_by(|a, b| a < b) {
        Ok(parts)
    } else {
        Err(wrong())
    }
}

/// Bind the packages of one app that were built in several forms, in the order of preference.
pub fn write_index(packages: &[PackageHead]) -> Result<WrittenIndex, Vec<PackageIssue>> {
    let mut issues = Vec::new();
    let mut found = |reason, path: &str| issues.push(PackageIssue::new(reason, path));
    let entry = |package: &PackageHead| Entry {
        media_type: MANIFEST_TYPE.to_owned(),
        digest: package.digest.clone(),
        size: package.size,
        annotations: Annotations {
            form: package.config.form,
        },
    };
    let index = write(&Index {
        schema_version: 2,
        media_type: INDEX_TYPE.to_owned(),
        manifests: packages.iter().map(entry).collect(),
    });
    let index = index.filter(|_| packages.iter().all(|package| is_digest(&package.digest)));
    if packages.is_empty() {
        found(PackageReason::PartMissing, "index");
    }
    let configs: Vec<_> = packages.iter().map(|package| &package.config).collect();
    if let Some((first, rest)) = configs.split_first() {
        let same = [
            ("commit", rest.iter().all(|c| c.commit == first.commit)),
            ("name", rest.iter().all(|c| c.name == first.name)),
            ("spec", rest.iter().all(|c| c.spec == first.spec)),
            ("version", rest.iter().all(|c| c.version == first.version)),
        ];
        for (key, _) in same.iter().filter(|(_, same)| !same) {
            found(PackageReason::NotOneApp, key);
        }
    }
    for (at, config) in configs.iter().enumerate() {
        if configs[..at].iter().any(|other| other.form == config.form) {
            found(PackageReason::FormTwice, config.form.name());
        }
    }
    if index.is_none() {
        found(PackageReason::JsonForm, "index");
    }
    match index {
        Some(index) if issues.is_empty() => Ok(WrittenIndex {
            digest: digest_of(&index),
            index,
        }),
        _ => Err(issues),
    }
}

/// Check an index against its digest and list its packages.
pub fn read_index(digest: &str, index: &[u8]) -> Result<Vec<IndexEntry>, PackageIssue> {
    if digest_of(index) != digest {
        return Err(PackageIssue::new(PackageReason::NotAsStated, "index"));
    }
    let wrong = || PackageIssue::new(PackageReason::JsonForm, "index");
    let value: Index = read(index).ok_or_else(wrong)?;
    let fits = |entry: &Entry| entry.media_type == MANIFEST_TYPE && is_digest(&entry.digest);
    if value.schema_version != 2
        || value.media_type != INDEX_TYPE
        || value.manifests.is_empty()
        || !value.manifests.iter().all(fits)
    {
        return Err(wrong());
    }
    let mut packages: Vec<IndexEntry> = Vec::new();
    for entry in value.manifests {
        let form = entry.annotations.form;
        if packages.iter().any(|package| package.form == form) {
            return Err(PackageIssue::new(PackageReason::FormTwice, form.name()));
        }
        packages.push(IndexEntry {
            form,
            digest: entry.digest,
            size: entry.size,
        });
    }
    Ok(packages)
}
