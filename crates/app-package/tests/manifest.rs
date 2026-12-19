// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_app_package::*;
use serde::Deserialize;
use sha2::{Digest, Sha256};

type Failure = Box<dyn std::error::Error>;

fn digest_of(bytes: &[u8]) -> String {
    let digits = Sha256::digest(bytes);
    let digits: String = digits.iter().map(|b| format!("{b:02x}")).collect();
    format!("sha256:{digits}")
}

#[derive(Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Issue {
    code: String,
    reason: String,
    path: String,
}

impl From<PackageIssue> for Issue {
    fn from(issue: PackageIssue) -> Self {
        Self {
            code: issue.code().to_owned(),
            reason: issue.reason.name().to_owned(),
            path: issue.path,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Vectors {
    manifests: Vec<Manifest>,
    bound: Vec<Bound>,
    listed: Vec<Listed>,
    types: Vec<(String, String)>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    note: String,
    manifest: String,
    digest: Option<String>,
    parts: Option<Vec<Part>>,
    issue: Option<Issue>,
}

#[derive(Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Part {
    part: String,
    digest: String,
    size: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Bound {
    note: String,
    packages: Vec<Head>,
    digest: Option<String>,
    index: Option<String>,
    issues: Option<Vec<Issue>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Head {
    digest: String,
    size: usize,
    config: PackageConfig,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Listed {
    note: String,
    index: String,
    digest: Option<String>,
    packages: Option<Vec<Entry>>,
    issue: Option<Issue>,
}

#[derive(Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Entry {
    form: PackageForm,
    digest: String,
    size: usize,
}

impl From<IndexEntry> for Entry {
    fn from(IndexEntry { form, digest, size }: IndexEntry) -> Self {
        Self { form, digest, size }
    }
}

fn vectors() -> Result<Vectors, Failure> {
    let source = include_str!("../../../spec/app-package/vectors/index.json");
    Ok(serde_json::from_str(source)?)
}

#[test]
fn manifests() -> Result<(), Failure> {
    let rows = vectors()?.manifests;
    assert_eq!(rows.len(), 38);
    for row in rows {
        let manifest = row.manifest.as_bytes();
        let digest = row.digest.unwrap_or_else(|| digest_of(manifest));
        match read_manifest(&digest, manifest) {
            Ok(parts) => {
                let parts = parts.into_iter().map(|part| Part {
                    part: part.part.name().to_owned(),
                    digest: part.digest,
                    size: part.size,
                });
                assert_eq!(Some(parts.collect()), row.parts, "{}", row.note);
            }
            Err(found) => assert_eq!(Some(found.into()), row.issue, "{}", row.note),
        }
    }
    Ok(())
}

#[test]
fn indexes_are_written() -> Result<(), Failure> {
    let rows = vectors()?.bound;
    assert_eq!(rows.len(), 11);
    for row in rows {
        let heads = row.packages.into_iter().map(|head| PackageHead {
            digest: head.digest,
            size: head.size,
            config: head.config,
        });
        let heads: Vec<_> = heads.collect();
        match write_index(&heads) {
            Ok(written) => {
                let index = str::from_utf8(&written.index)?;
                assert_eq!(Some(index), row.index.as_deref(), "{}", row.note);
                assert_eq!(Some(&written.digest), row.digest.as_ref(), "{}", row.note);
                let found = read_index(&written.digest, &written.index)?;
                let same = |(entry, head): (&IndexEntry, &PackageHead)| {
                    (entry.form, &entry.digest, entry.size)
                        == (head.config.form, &head.digest, head.size)
                };
                assert_eq!(found.len(), heads.len());
                assert!(found.iter().zip(&heads).all(same), "{}", row.note);
            }
            Err(found) => {
                let found: Vec<Issue> = found.into_iter().map(Issue::from).collect();
                assert_eq!(Some(found), row.issues, "{}", row.note);
            }
        }
    }
    Ok(())
}

#[test]
fn indexes_are_read() -> Result<(), Failure> {
    let rows = vectors()?.listed;
    assert_eq!(rows.len(), 13);
    for row in rows {
        let index = row.index.as_bytes();
        let digest = row.digest.unwrap_or_else(|| digest_of(index));
        match read_index(&digest, index) {
            Ok(found) => {
                let found: Vec<Entry> = found.into_iter().map(Entry::from).collect();
                assert_eq!(Some(found), row.packages, "{}", row.note);
            }
            Err(found) => assert_eq!(Some(found.into()), row.issue, "{}", row.note),
        }
    }
    Ok(())
}

#[test]
fn media_types() -> Result<(), Failure> {
    let rows = vectors()?.types;
    assert_eq!(rows.len(), 64);
    for (path, media_type) in rows {
        assert_eq!(media_type_of(&path), media_type, "{path}");
    }
    Ok(())
}

#[test]
fn bytes_that_are_no_text() {
    let data = [0x7b, 0xff, 0x7d];
    let reason = |found: Result<(), PackageIssue>| found.err().map(|issue| issue.reason);
    let digest = digest_of(&data);
    let manifest = read_manifest(&digest, &data).map(drop);
    let index = read_index(&digest, &data).map(drop);
    assert_eq!(
        [manifest, index].map(reason),
        [Some(PackageReason::JsonForm); 2]
    );
}
