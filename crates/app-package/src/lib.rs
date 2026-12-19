// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

mod archive;
mod characters;
mod config;
mod json;
mod manifest;
mod package;
mod paths;
mod types;

pub use archive::{ArchiveFacts, ArchiveRules, PackageFile, read_archive, write_archive};
pub use config::{
    AssetFacts, ClearedFinding, FileList, MarkContext, MigrationFacts, MigrationPhase,
    PackageBuild, PackageConfig, PackageForm, PackageMark,
};
pub use json::{read_sorted_json, write_sorted_json};
pub use manifest::{
    IndexEntry, PackageHead, PackagePart, PartName, WrittenIndex, read_index, read_manifest,
    write_index,
};
pub use package::{
    MigrationFile, PackageContent, PackageInput, WrittenPackage, read_package, write_package,
};
pub use paths::{PackageIssue, PackageReason};
pub use types::media_type_of;
