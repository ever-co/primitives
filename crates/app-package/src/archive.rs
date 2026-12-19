// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::paths::{PackageIssue, PackageReason, conflicts, path_reason, split_path};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::cmp::Ordering;

const BLOCK: usize = 512;
const END: usize = 2 * BLOCK;
const MAX_SIZE: u64 = 0o77_777_777_777;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageFile<'a> {
    pub path: Cow<'a, str>,
    pub bytes: &'a [u8],
}

impl<'a> PackageFile<'a> {
    #[must_use]
    pub const fn new(path: &'a str, bytes: &'a [u8]) -> Self {
        Self {
            path: Cow::Borrowed(path),
            bytes,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ArchiveRules {
    /// The archive holds code, so every file except a WebAssembly module must be ASCII.
    pub code: bool,
}

/// What the signed head of a package says about an archive.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ArchiveFacts {
    pub files: usize,
    pub bytes: usize,
}

const fn padded(size: usize) -> usize {
    size.next_multiple_of(BLOCK)
}

/// The only head an entry may have: an ordinary file, mode 0644, owner 0, time 0.
fn head(path: &[u8], size: usize) -> Option<[u8; BLOCK]> {
    let (prefix, name) = split_path(path)?;
    let mut bytes = [0; BLOCK];
    let mut put = |at: usize, text: &[u8]| bytes[at..at + text.len()].copy_from_slice(text);
    put(0, name);
    put(100, b"0000644");
    put(108, b"0000000");
    put(116, b"0000000");
    put(124, format!("{size:011o}").as_bytes());
    put(136, b"00000000000");
    put(148, b"        0");
    put(257, b"ustar\x0000");
    put(329, b"0000000");
    put(337, b"0000000");
    put(345, prefix);
    let sum: u32 = bytes.iter().copied().map(u32::from).sum();
    bytes[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
    Some(bytes)
}

fn is_code(bytes: &[u8]) -> bool {
    bytes.starts_with(b"\0asm") || bytes.is_ascii()
}

/// Write files as one archive. The same files give the same bytes in any order and on any system.
pub fn write_archive(
    files: &[PackageFile<'_>],
    rules: ArchiveRules,
) -> Result<Vec<u8>, Vec<PackageIssue>> {
    let mut entries: Vec<_> = files.iter().collect();
    entries.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
    let twice = conflicts(entries.iter().map(|file| file.path.as_ref()));
    let mut issues = Vec::new();
    for (index, file) in entries.iter().enumerate() {
        let large = u64::try_from(file.bytes.len()).is_ok_and(|size| size > MAX_SIZE);
        let reasons = [
            path_reason(&file.path),
            twice.contains(&index).then_some(PackageReason::PathTwice),
            large.then_some(PackageReason::ArchiveForm),
            (rules.code && !is_code(file.bytes)).then_some(PackageReason::NotAscii),
        ];
        let found = reasons.into_iter().flatten();
        issues.extend(found.map(|reason| PackageIssue::new(reason, &file.path)));
    }
    if !issues.is_empty() {
        return Err(issues);
    }

    let content: usize = entries.iter().map(|f| BLOCK + padded(f.bytes.len())).sum();
    let mut archive = Vec::with_capacity(content + END);
    for file in entries {
        if let Some(head) = head(file.path.as_bytes(), file.bytes.len()) {
            archive.extend_from_slice(&head);
        }
        archive.extend_from_slice(file.bytes);
        archive.resize(padded(archive.len()), 0);
    }
    archive.resize(archive.len() + END, 0);
    Ok(archive)
}

fn field(bytes: &[u8]) -> &[u8] {
    bytes.split(|&b| b == 0).next().unwrap_or(bytes)
}

fn path_of(entry: &[u8]) -> Option<Cow<'_, str>> {
    let name = str::from_utf8(field(&entry[..100])).ok()?;
    let prefix = str::from_utf8(field(&entry[345..500])).ok()?;
    Some(if prefix.is_empty() {
        Cow::Borrowed(name)
    } else {
        Cow::Owned(format!("{prefix}/{name}"))
    })
}

fn size_of(entry: &[u8]) -> usize {
    let digits = &entry[124..135];
    let octal = digits.iter().all(|digit| (b'0'..=b'7').contains(digit));
    let text = str::from_utf8(digits).ok().filter(|_| octal);
    text.and_then(|text| usize::from_str_radix(text, 8).ok())
        .unwrap_or_default()
}

/// Read an archive that nobody has checked yet. It is refused unless it is exactly what
/// `write_archive` would have written and what the head of the package states. The files borrow from
/// the archive.
pub fn read_archive(
    archive: &[u8],
    stated: ArchiveFacts,
    rules: ArchiveRules,
) -> Result<Vec<PackageFile<'_>>, PackageIssue> {
    let refuse = |reason, path: &str| Err(PackageIssue::new(reason, path));
    if archive.len() != stated.bytes {
        return refuse(PackageReason::NotAsStated, "");
    }
    let mut files: Vec<PackageFile<'_>> = Vec::new();
    let mut rest = archive;
    while rest.len() > END {
        if files.len() == stated.files {
            return refuse(PackageReason::NotAsStated, "");
        }
        let (entry, after) = rest.split_at(BLOCK);
        let Some(path) = path_of(entry) else {
            return refuse(PackageReason::PathForm, "");
        };
        match entry[156] {
            b'0' => {}
            0 => return refuse(PackageReason::ArchiveForm, &path),
            _ => return refuse(PackageReason::NotAFile, &path),
        }
        if let Some(reason) = path_reason(&path) {
            return refuse(reason, &path);
        }
        let size = size_of(entry);
        let before = files.last();
        match before.map_or(Ordering::Less, |f| f.path.as_bytes().cmp(path.as_bytes())) {
            Ordering::Less => {}
            Ordering::Equal => return refuse(PackageReason::PathTwice, &path),
            Ordering::Greater => return refuse(PackageReason::ArchiveForm, &path),
        }
        let fits = after.len() >= END && size <= after.len() - END;
        let same = head(path.as_bytes(), size).is_some_and(|head| head == entry);
        if !fits || padded(size) > after.len() - END || !same {
            return refuse(PackageReason::ArchiveForm, &path);
        }
        let (content, next) = after.split_at(padded(size));
        let (bytes, padding) = content.split_at(size);
        if padding.iter().any(|&b| b != 0) {
            return refuse(PackageReason::ArchiveForm, &path);
        }
        files.push(PackageFile { path, bytes });
        rest = next;
    }
    if rest.len() != END || rest.iter().any(|&b| b != 0) {
        return refuse(PackageReason::ArchiveForm, "");
    }
    if files.len() != stated.files {
        return refuse(PackageReason::NotAsStated, "");
    }
    if let Some(&index) = conflicts(files.iter().map(|f| f.path.as_ref())).first() {
        return refuse(PackageReason::PathTwice, &files[index].path);
    }
    match files.iter().find(|f| rules.code && !is_code(f.bytes)) {
        Some(file) => refuse(PackageReason::NotAscii, &file.path),
        None => Ok(files),
    }
}
