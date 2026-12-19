// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_app_package::*;
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

type Failure = Box<dyn std::error::Error>;

/// Bytes as text, a run of zero bytes as a number, and the rest in hexadecimal digits.
#[derive(Deserialize)]
#[serde(untagged)]
enum Chunk {
    Zeros(usize),
    Text(String),
    Hex { hex: String },
}

fn hex(digits: &str) -> Result<Vec<u8>, Failure> {
    let pairs = digits.as_bytes().chunks(2);
    pairs
        .map(|pair| Ok(u8::from_str_radix(str::from_utf8(pair)?, 16)?))
        .collect()
}

fn join(chunks: &[Chunk]) -> Result<Vec<u8>, Failure> {
    let mut out = Vec::new();
    for chunk in chunks {
        match chunk {
            Chunk::Zeros(count) => out.resize(out.len() + count, 0),
            Chunk::Text(text) => out.extend_from_slice(text.as_bytes()),
            Chunk::Hex { hex: digits } => out.extend(hex(digits)?),
        }
    }
    Ok(out)
}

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

fn issues(found: Vec<PackageIssue>) -> Vec<Issue> {
    found.into_iter().map(Issue::from).collect()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Vectors {
    written: Vec<Written>,
    read: Vec<Read>,
    bound: Vec<Bound>,
    listed: Vec<Listed>,
    types: Vec<(String, String)>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    path: String,
    text: Option<String>,
    hex: Option<String>,
    phase: Option<MigrationPhase>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    name: String,
    version: String,
    form: PackageForm,
    commit: Option<String>,
    build: PackageBuild,
    #[serde(default)]
    marks: Vec<PackageMark>,
    spec: String,
    #[serde(default)]
    worker: Vec<File>,
    #[serde(default)]
    assets: Vec<File>,
    #[serde(default)]
    migrations: Vec<File>,
    tools: Option<Value>,
    image: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    note: String,
    input: Input,
    digest: Option<String>,
    manifest: Option<String>,
    config: Option<String>,
    issues: Option<Vec<Issue>>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Swapped {
    digest: String,
    blob: Vec<Chunk>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Read {
    note: String,
    manifest: String,
    digest: Option<String>,
    blobs: Vec<Vec<Chunk>>,
    swapped: Option<Swapped>,
    issue: Option<Issue>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Bound {
    note: String,
    packages: Vec<Input>,
    digest: Option<String>,
    index: Option<String>,
    issues: Option<Vec<Issue>>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    form: PackageForm,
    digest: String,
    size: usize,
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

fn vectors() -> Result<Vectors, Failure> {
    let text = include_str!("../../../spec/app-package/vectors/packages.json");
    Ok(serde_json::from_str(text)?)
}

type Bytes = Vec<Vec<u8>>;

fn contents(files: &[File]) -> Result<Bytes, Failure> {
    let bytes = files.iter().map(|file| match (&file.text, &file.hex) {
        (Some(text), None) => Ok(text.clone().into_bytes()),
        (None, Some(digits)) => hex(digits),
        _ => Err("invalid fixture".into()),
    });
    bytes.collect()
}

fn files<'a>(files: &'a [File], bytes: &'a Bytes) -> Vec<PackageFile<'a>> {
    let pairs = files.iter().zip(bytes);
    pairs
        .map(|(file, bytes)| PackageFile::new(&file.path, bytes))
        .collect()
}

impl Input {
    fn contents(&self) -> Result<[Bytes; 3], Failure> {
        Ok([
            contents(&self.worker)?,
            contents(&self.assets)?,
            contents(&self.migrations)?,
        ])
    }

    fn package<'a>(&'a self, [worker, assets, migrations]: &'a [Bytes; 3]) -> PackageInput<'a> {
        let pairs = files(&self.migrations, migrations).into_iter();
        let pairs = pairs.zip(&self.migrations);
        PackageInput {
            name: &self.name,
            version: &self.version,
            form: self.form,
            commit: self.commit.as_deref(),
            build: self.build.clone(),
            marks: self.marks.clone(),
            spec: self.spec.as_bytes(),
            worker: files(&self.worker, worker),
            assets: files(&self.assets, assets),
            migrations: pairs
                .map(|(file, given)| MigrationFile {
                    file,
                    phase: given.phase,
                })
                .collect(),
            tools: self.tools.clone(),
            image: self.image.as_deref(),
        }
    }
}

fn same_files(read: &[PackageFile<'_>], given: &[PackageFile<'_>]) -> bool {
    read.len() == given.len() && given.iter().all(|file| read.contains(file))
}

#[test]
fn packages_are_written_and_read_back() -> Result<(), Failure> {
    let rows = vectors()?.written;
    assert_eq!(rows.len(), 70);
    for row in rows {
        let bytes = row.input.contents()?;
        let mut input = row.input.package(&bytes);
        let result = write_package(input.clone());
        if let Some(expected) = row.issues {
            let found = issues(result.err().unwrap_or_default());
            assert_eq!(found, expected, "{}", row.note);
            continue;
        }
        let written = result.map_err(|found| format!("{}: {found:?}", row.note))?;
        let manifest = str::from_utf8(&written.manifest)?;
        assert_eq!(Some(manifest), row.manifest.as_deref(), "{}", row.note);
        assert_eq!(Some(&written.head.digest), row.digest.as_ref());

        let parts = read_manifest(&written.head.digest, &written.manifest)?;
        let config = parts
            .first()
            .and_then(|part| written.blobs.get(&part.digest));
        let config = config.map(|bytes| str::from_utf8(bytes)).transpose()?;
        assert_eq!(config, row.config.as_deref(), "{}", row.note);
        assert_eq!(parts.len(), written.blobs.len(), "{}", row.note);

        let back = read_package(&written.head.digest, &written.manifest, &written.blobs)?;
        assert_eq!(back.head, written.head, "{}", row.note);
        assert_eq!(back.spec, input.spec);
        assert_eq!(back.tools, input.tools);
        assert!(same_files(&back.worker, &input.worker), "{}", row.note);
        assert!(same_files(&back.assets, &input.assets), "{}", row.note);
        let migrations: Vec<_> = input.migrations.iter().map(|m| m.file.clone()).collect();
        assert!(same_files(&back.migrations, &migrations), "{}", row.note);

        input.worker.reverse();
        input.assets.reverse();
        input.migrations.reverse();
        input.marks.reverse();
        input
            .build
            .cleared
            .iter_mut()
            .for_each(|list| list.reverse());
        let turned = write_package(input).map_err(|found| format!("{found:?}"))?;
        assert_eq!(turned.head, written.head, "{}", row.note);
    }
    Ok(())
}

#[test]
fn packages_are_read_without_trust() -> Result<(), Failure> {
    let rows = vectors()?.read;
    assert_eq!(rows.len(), 90);
    for row in rows {
        let mut blobs = BTreeMap::new();
        for chunks in &row.blobs {
            let blob = join(chunks)?;
            blobs.insert(digest_of(&blob), blob);
        }
        if let Some(swapped) = row.swapped {
            blobs.insert(swapped.digest, join(&swapped.blob)?);
        }
        let manifest = row.manifest.as_bytes();
        let digest = row.digest.unwrap_or_else(|| digest_of(manifest));
        let result = read_package(&digest, manifest, &blobs);
        assert_eq!(result.err().map(Issue::from), row.issue, "{}", row.note);
    }
    Ok(())
}

#[test]
fn indexes() -> Result<(), Failure> {
    let Vectors { bound, listed, .. } = vectors()?;
    assert_eq!((bound.len(), listed.len()), (6, 13));
    for row in bound {
        let mut heads = Vec::new();
        for input in &row.packages {
            let bytes = input.contents()?;
            let written = write_package(input.package(&bytes));
            heads.push(written.map_err(|found| format!("{found:?}"))?.head);
        }
        match write_index(&heads) {
            Ok(written) => {
                let index = str::from_utf8(&written.index)?;
                assert_eq!(Some(index), row.index.as_deref(), "{}", row.note);
                assert_eq!(Some(&written.digest), row.digest.as_ref(), "{}", row.note);
            }
            Err(found) => assert_eq!(Some(issues(found)), row.issues, "{}", row.note),
        }
    }
    for row in listed {
        let index = row.index.as_bytes();
        let digest = row.digest.unwrap_or_else(|| digest_of(index));
        match read_index(&digest, index) {
            Ok(found) => {
                let expected = row.packages.unwrap_or_default().into_iter();
                let expected = expected.map(|entry| IndexEntry {
                    form: entry.form,
                    digest: entry.digest,
                    size: entry.size,
                });
                assert_eq!(found, expected.collect::<Vec<_>>(), "{}", row.note);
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
