// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::characters::is_assigned;
use std::collections::{BTreeSet, HashMap};
use std::fmt;
use unicode_normalization::UnicodeNormalization;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PackageReason {
    /// The path starts at the root of a disk.
    PathAbsolute,
    /// The path has a `..` segment.
    PathOutside,
    /// The path is not written in a way that every system reads alike.
    PathForm,
    /// A segment is the name of a device on some system.
    PathReserved,
    /// The path is there twice, also in other letter case or Unicode form, or is a folder of another
    /// path.
    PathTwice,
    /// The entry is a link, a folder, a device or an extension.
    NotAFile,
    /// There are more or fewer bytes or entries than stated.
    NotAsStated,
    /// The archive is not written in its one form.
    ArchiveForm,
    /// A JSON part is not in its one form or has other fields than it must have.
    JsonForm,
    /// A value of the configuration is not allowed.
    ValueForm,
    /// Something is not there that the form of the app needs or that the configuration names.
    PartMissing,
    /// The form of the app cannot have this part.
    PartForbidden,
    /// The path of a migration does not start with the name of a database.
    MigrationPath,
    /// A migration says something else about itself than the configuration, or not in its first line.
    MigrationMark,
    /// The packages of one index belong to different apps or versions.
    NotOneApp,
    /// An index has two packages of one form.
    FormTwice,
    PathTooLong,
    NotAscii,
}

impl PackageReason {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::PathAbsolute => "path_absolute",
            Self::PathOutside => "path_outside",
            Self::PathForm => "path_form",
            Self::PathReserved => "path_reserved",
            Self::PathTwice => "path_twice",
            Self::NotAFile => "not_a_file",
            Self::NotAsStated => "not_as_stated",
            Self::ArchiveForm => "archive_form",
            Self::JsonForm => "json_form",
            Self::ValueForm => "value_form",
            Self::PartMissing => "part_missing",
            Self::PartForbidden => "part_forbidden",
            Self::MigrationPath => "migration_path",
            Self::MigrationMark => "migration_mark",
            Self::NotOneApp => "not_one_app",
            Self::FormTwice => "form_twice",
            Self::PathTooLong => "path_too_long",
            Self::NotAscii => "not_ascii",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageIssue {
    pub reason: PackageReason,
    /// A path, a part of the package or a field of its configuration. Empty when the issue belongs to
    /// a whole archive.
    pub path: String,
}

impl PackageIssue {
    pub(crate) fn new(reason: PackageReason, path: &str) -> Self {
        Self {
            reason,
            path: path.to_owned(),
        }
    }

    /// The stable code for a caller: `package_unsafe`, `path_too_long`, `not_ascii` or `migration_mark`.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self.reason {
            PackageReason::PathTooLong | PackageReason::NotAscii | PackageReason::MigrationMark => {
                self.reason.name()
            }
            _ => "package_unsafe",
        }
    }
}
impl fmt::Display for PackageIssue {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{}: {}", self.code(), self.reason.name())?;
        if !self.path.is_empty() {
            write!(out, " {:?}", self.path)?;
        }
        Ok(())
    }
}
impl std::error::Error for PackageIssue {}

/// Split a path into the two fields of an archive entry. A path of at most 100 bytes stands whole in
/// the name. A longer one is split at its last slash that leaves at most 155 bytes before and at
/// most 100 after it.
pub(crate) fn split_path(path: &[u8]) -> Option<(&[u8], &[u8])> {
    if path.len() <= 100 {
        return Some((&[], path));
    }
    let at = path.iter().take(156).rposition(|&b| b == b'/')?;
    let (prefix, name) = (&path[..at], &path[at + 1..]);
    (path.len() <= 255 && !prefix.is_empty() && (1..=100).contains(&name.len()))
        .then_some((prefix, name))
}

fn is_device(segment: &str) -> bool {
    let name = segment.split('.').next().unwrap_or(segment);
    let name = name.trim_end_matches(' ').to_ascii_lowercase();
    let numbered = |prefix| {
        name.strip_prefix(prefix).is_some_and(|rest: &str| {
            let mut rest = rest.chars();
            matches!(
                (rest.next(), rest.next()),
                (Some('1'..='9' | '\u{b9}' | '\u{b2}' | '\u{b3}'), None)
            )
        })
    };
    matches!(
        name.as_str(),
        "con" | "prn" | "aux" | "nul" | "conin$" | "conout$"
    ) || numbered("com")
        || numbered("lpt")
}

/// Whether this is the folder of Git itself. The second name is its short one on Windows.
fn is_repository(segment: &str) -> bool {
    [".git", "git~1"]
        .iter()
        .any(|name| segment.eq_ignore_ascii_case(name))
}

/// Check one path on its own. `None` means that it may stand in a package.
pub(crate) fn path_reason(path: &str) -> Option<PackageReason> {
    let spoiled = |c: char| c.is_ascii_control() || "\\<>:\"|?*".contains(c);
    if path.starts_with('/') {
        Some(PackageReason::PathAbsolute)
    } else if path.split('/').any(|segment| segment == "..") {
        Some(PackageReason::PathOutside)
    } else if path.contains(spoiled)
        || !is_assigned(path)
        || path
            .split('/')
            .any(|segment| segment.is_empty() || segment.ends_with(['.', ' ']))
    {
        Some(PackageReason::PathForm)
    } else if path
        .split('/')
        .any(|segment| is_device(segment) || is_repository(segment))
    {
        Some(PackageReason::PathReserved)
    } else if split_path(path.as_bytes()).is_none() {
        Some(PackageReason::PathTooLong)
    } else {
        None
    }
}

/// Two paths with the same key are one file on a system that ignores letter case or the Unicode form.
/// The last step is lowercase, because a later Unicode version may give an old letter its first capital.
/// A path with a newer character is refused anyway, and is compared as it is.
fn folded(path: &str) -> String {
    if !is_assigned(path) {
        return path.to_owned();
    }
    let normal: String = path.nfc().collect();
    let lower = normal.to_lowercase().to_uppercase().to_lowercase();
    lower.nfc().collect()
}

/// Give the positions of the paths that another one already takes.
pub(crate) fn conflicts<'a>(paths: impl Iterator<Item = &'a str>) -> BTreeSet<usize> {
    let mut files = HashMap::new();
    let mut found = BTreeSet::new();
    for (index, path) in paths.enumerate() {
        let first = *files.entry(folded(path)).or_insert(index);
        if first != index {
            found.insert(index);
        }
    }
    for key in files.keys() {
        let borders = key.match_indices('/').filter(|&(at, _)| at > 0);
        let folders = borders.map(|(at, _)| &key[..at]);
        found.extend(folders.filter_map(|folder| files.get(folder)));
    }
    found
}
