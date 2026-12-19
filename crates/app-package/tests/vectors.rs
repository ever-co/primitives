// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_app_package::*;
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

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
struct Archives {
    written: Vec<Written>,
    read: Vec<Read>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    path: String,
    text: Option<String>,
    zeros: Option<usize>,
    hex: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    note: String,
    #[serde(default)]
    code: bool,
    files: Vec<File>,
    #[serde(default)]
    archive: Vec<Chunk>,
    sha256: Option<String>,
    issues: Option<Vec<Issue>>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Read {
    note: String,
    #[serde(default)]
    code: bool,
    files: usize,
    bytes: Option<usize>,
    archive: Vec<Chunk>,
    issue: Option<Issue>,
}

impl File {
    fn content(&self) -> Result<Vec<u8>, Failure> {
        Ok(match (&self.text, self.zeros, &self.hex) {
            (Some(text), None, None) => text.clone().into_bytes(),
            (None, Some(count), None) => vec![0; count],
            (None, None, Some(digits)) => hex(digits)?,
            _ => return Err("invalid fixture".into()),
        })
    }
}

#[test]
fn archives() -> Result<(), Failure> {
    let rows: Archives = serde_json::from_str(include_str!(
        "../../../spec/app-package/vectors/archives.json"
    ))?;
    assert_eq!((rows.written.len(), rows.read.len()), (20, 52));
    for row in rows.written {
        let contents: Vec<_> = row
            .files
            .iter()
            .map(File::content)
            .collect::<Result<_, _>>()?;
        let files: Vec<_> = row
            .files
            .iter()
            .zip(&contents)
            .map(|(file, bytes)| PackageFile::new(&file.path, bytes))
            .collect();
        let rules = ArchiveRules { code: row.code };
        let result = write_archive(&files, rules);
        if let Some(expected) = row.issues {
            let issues = result.err().unwrap_or_default();
            let issues: Vec<Issue> = issues.into_iter().map(Issue::from).collect();
            assert_eq!(issues, expected, "{}", row.note);
            continue;
        }
        let archive = result.map_err(|issues| format!("{}: {issues:?}", row.note))?;
        assert!(archive == join(&row.archive)?, "{}", row.note);
        let digest: String = Sha256::digest(&archive)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(Some(digest), row.sha256, "{}", row.note);

        let stated = ArchiveFacts {
            files: files.len(),
            bytes: archive.len(),
        };
        let back = read_archive(&archive, stated, rules)?;
        assert!(files.iter().all(|file| back.contains(file)), "{}", row.note);
    }
    for row in rows.read {
        let archive = join(&row.archive)?;
        let stated = ArchiveFacts {
            files: row.files,
            bytes: row.bytes.unwrap_or(archive.len()),
        };
        let result = read_archive(&archive, stated, ArchiveRules { code: row.code });
        assert_eq!(result.err().map(Issue::from), row.issue, "{}", row.note);
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Paths {
    single: Vec<Single>,
    pairs: Vec<Pair>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Single {
    #[serde(default, rename = "note")]
    _note: String,
    path: String,
    reason: Option<String>,
    name: Option<usize>,
    prefix: Option<usize>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pair {
    #[serde(default, rename = "note")]
    _note: String,
    paths: [String; 2],
    conflict: Option<String>,
}

#[test]
fn only_characters_of_one_version_of_unicode_may_stand_in_a_path() -> Result<(), Failure> {
    let table = include_str!("../../../spec/app-package/characters.json");
    assert_eq!(include_str!("../src/characters.json"), table);
    let table: Value = serde_json::from_str(table)?;
    let mut at = 0;
    let runs = table["runs"].as_array().ok_or("no runs")?;
    for (index, length) in runs.iter().enumerate() {
        let length = u32::try_from(length.as_u64().ok_or("no number")?)?;
        for character in [at, at + length - 1].into_iter().filter_map(char::from_u32) {
            if !character.is_ascii() {
                let path = character.to_string();
                let files = [PackageFile::new(&path, b"")];
                let accepted = write_archive(&files, ArchiveRules::default()).is_ok();
                assert_eq!(accepted, index % 2 == 0, "{character:?}");
            }
        }
        at += length;
    }
    assert_eq!(at, 0x11_0000);
    Ok(())
}

#[test]
fn paths() -> Result<(), Failure> {
    let rows: Paths =
        serde_json::from_str(include_str!("../../../spec/app-package/vectors/paths.json"))?;
    assert_eq!((rows.single.len(), rows.pairs.len()), (104, 24));
    for row in rows.single {
        match write_archive(&[PackageFile::new(&row.path, b"")], ArchiveRules::default()) {
            Ok(archive) => {
                let length = |field: &[u8]| field.iter().take_while(|&&b| b != 0).count();
                let name = Some(length(&archive[..100]));
                let prefix = Some(length(&archive[345..500]));
                assert_eq!((name, prefix, None), (row.name, row.prefix, row.reason));
            }
            Err(issues) => {
                let names: Vec<_> = issues.iter().map(|issue| issue.reason.name()).collect();
                assert_eq!(names, Vec::from_iter(row.reason.as_deref()), "{}", row.path);
            }
        }
    }
    for row in rows.pairs {
        let files = row.paths.each_ref().map(|path| PackageFile::new(path, b""));
        let issues = write_archive(&files, ArchiveRules::default())
            .err()
            .unwrap_or_default();
        let found: Vec<_> = issues.iter().map(|i| (i.reason, i.path.as_str())).collect();
        let conflict = row.conflict.as_deref();
        let expected = conflict.map(|path| (PackageReason::PathTwice, path));
        assert_eq!(found, Vec::from_iter(expected), "{:?}", row.paths);
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct JsonRows {
    values: Vec<JsonValue>,
    texts: Vec<JsonText>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct JsonValue {
    note: String,
    value: Value,
    text: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct JsonText {
    note: String,
    text: Option<String>,
    hex: Option<String>,
    valid: bool,
}

#[test]
fn json() -> Result<(), Failure> {
    let rows: JsonRows =
        serde_json::from_str(include_str!("../../../spec/app-package/vectors/json.json"))?;
    assert_eq!((rows.values.len(), rows.texts.len()), (29, 28));
    for row in rows.values {
        let bytes = write_sorted_json(&row.value);
        let text = bytes.clone().map(String::from_utf8).transpose()?;
        assert_eq!(text, row.text, "{}", row.note);
        if let Some(bytes) = bytes {
            assert!(read_sorted_json(&bytes).is_some(), "{}", row.note);
        }
    }
    for row in rows.texts {
        let bytes = match (row.text, row.hex) {
            (Some(text), None) => text.into_bytes(),
            (None, Some(digits)) => hex(&digits)?,
            _ => return Err("invalid fixture".into()),
        };
        assert_eq!(
            read_sorted_json(&bytes).is_some(),
            row.valid,
            "{}",
            row.note
        );
    }
    Ok(())
}
