// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::archive::{ArchiveFacts, ArchiveRules, PackageFile, read_archive, write_archive};
use crate::config::{
    AssetFacts, FileList, MigrationFacts, MigrationPhase, PackageBuild, PackageConfig, PackageForm,
    PackageMark, config_issues, mark_order, read_config, write_config,
};
use crate::json::{read_sorted_json, write_sorted_json};
use crate::manifest::{
    PackageHead, PackagePart, PartName, digest_of, read_manifest, write_manifest,
};
use crate::paths::{PackageIssue, PackageReason};
use crate::types::media_type_of;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const MAX_SPEC: usize = 256 * 1024;

/// A migration. Its path starts with the name of the database that it belongs to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MigrationFile<'a> {
    pub file: PackageFile<'a>,
    /// Name a file `Contract` that cannot say so in its first line.
    pub phase: Option<MigrationPhase>,
}

#[derive(Clone, Debug)]
pub struct PackageInput<'a> {
    pub name: &'a str,
    pub version: &'a str,
    pub form: PackageForm,
    pub commit: Option<&'a str>,
    pub build: PackageBuild,
    pub marks: Vec<PackageMark>,
    /// The document that describes the app, byte for byte.
    pub spec: &'a [u8],
    pub worker: Vec<PackageFile<'a>>,
    pub assets: Vec<PackageFile<'a>>,
    pub migrations: Vec<MigrationFile<'a>>,
    pub tools: Option<Value>,
    /// Digest of the container image.
    pub image: Option<&'a str>,
}

#[derive(Clone, Debug)]
pub struct WrittenPackage {
    pub head: PackageHead,
    pub manifest: Vec<u8>,
    /// Every part by its digest.
    pub blobs: BTreeMap<String, Vec<u8>>,
}

/// A package whose every byte was checked.
#[derive(Clone, Debug)]
pub struct PackageContent<'a> {
    pub head: PackageHead,
    pub spec: &'a [u8],
    pub worker: Vec<PackageFile<'a>>,
    pub assets: Vec<PackageFile<'a>>,
    pub migrations: Vec<PackageFile<'a>>,
    pub tools: Option<Value>,
}

fn issue(reason: PackageReason, path: &str) -> PackageIssue {
    PackageIssue::new(reason, path)
}

fn inside(part: PartName, found: &PackageIssue) -> PackageIssue {
    if found.path.is_empty() {
        issue(found.reason, part.name())
    } else {
        issue(found.reason, &format!("{}/{}", part.name(), found.path))
    }
}

fn is_spec(bytes: &[u8]) -> bool {
    (1..=MAX_SPEC).contains(&bytes.len()) && str::from_utf8(bytes).is_ok()
}

enum Stated {
    Nothing,
    Phase(MigrationPhase),
    Mistaken,
}

fn blank(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t')
}

fn skip_blank(bytes: &[u8]) -> &[u8] {
    let start = bytes.iter().position(|&b| !blank(b)).unwrap_or(bytes.len());
    &bytes[start..]
}

/// Find the line `-- ever: contract`. It counts only as the first line, in this letter case and without
/// a blank before the colon, so anything else that starts like it is a mistake.
fn stated_phase(bytes: &[u8]) -> Stated {
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    for (at, line) in bytes.split(|&b| b == b'\n').enumerate() {
        let comment = skip_blank(line).strip_prefix(b"--").map(skip_blank);
        let Some((mark, rest)) = comment.and_then(|text| text.split_at_checked(4)) else {
            continue;
        };
        let word = skip_blank(rest).strip_prefix(b":").map(skip_blank);
        let (true, Some(word)) = (mark.eq_ignore_ascii_case(b"ever"), word) else {
            continue;
        };
        let is_exact = at == 0 && mark == b"ever" && rest.starts_with(b":");
        let end = word.iter().rposition(|&b| !blank(b) && b != b'\r');
        return match &word[..end.map_or(0, |end| end + 1)] {
            b"contract" if is_exact => Stated::Phase(MigrationPhase::Contract),
            b"expand" if is_exact => Stated::Phase(MigrationPhase::Expand),
            _ => Stated::Mistaken,
        };
    }
    Stated::Nothing
}

/// Check what the configuration says about the content of files.
fn content_issues(
    config: &PackageConfig,
    worker: &[PackageFile<'_>],
    assets: &[PackageFile<'_>],
    migrations: &[PackageFile<'_>],
) -> Vec<PackageIssue> {
    let facts = config.migrations.iter().flat_map(|list| &list.files);
    let wrong =
        migrations
            .iter()
            .zip(facts)
            .filter(|(file, fact)| match stated_phase(file.bytes) {
                Stated::Nothing | Stated::Phase(MigrationPhase::Expand) => false,
                Stated::Phase(MigrationPhase::Contract) => fact.phase != MigrationPhase::Contract,
                Stated::Mistaken => true,
            });
    let mut issues: Vec<_> = wrong
        .map(|(file, _)| {
            let path = format!("migrations/{}", file.path);
            issue(PackageReason::MigrationMark, &path)
        })
        .collect();
    let names = |part: &'static str, files: &[PackageFile<'_>]| -> Vec<String> {
        let paths = files.iter().map(|file| format!("{part}/{}", file.path));
        paths.collect()
    };
    let mut known = BTreeSet::from_iter(names("assets", assets));
    known.extend(names("worker", worker));
    let marks = config.marks.iter().flatten();
    let lost = marks.filter(|mark| !known.contains(&mark.file));
    issues.extend(lost.map(|mark| issue(PackageReason::PartMissing, &mark.file)));
    issues
}

/// The archive of some files, and the files in its order.
type Packed<'a> = (Vec<u8>, Vec<PackageFile<'a>>);

fn pack<'a>(
    part: PartName,
    files: &[PackageFile<'a>],
    issues: &mut Vec<PackageIssue>,
) -> Option<Packed<'a>> {
    if files.is_empty() {
        return None;
    }
    let rules = ArchiveRules {
        code: part == PartName::Worker,
    };
    match write_archive(files, rules) {
        Ok(archive) => {
            let mut files = files.to_vec();
            files.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
            Some((archive, files))
        }
        Err(found) => {
            issues.extend(found.iter().map(|found| inside(part, found)));
            None
        }
    }
}

fn files_of<'a, 'b>(packed: Option<&'b Packed<'a>>) -> &'b [PackageFile<'a>] {
    packed.map_or(&[], |(_, files)| files)
}

fn listed<T>(items: Vec<T>) -> Option<Vec<T>> {
    (!items.is_empty()).then_some(items)
}

/// Write a package: its parts as blobs, the configuration that describes them and the manifest that
/// names them all. The digest of the manifest is the name of the package. The same input gives the
/// same digest in any order of the files.
pub fn write_package(input: PackageInput<'_>) -> Result<WrittenPackage, Vec<PackageIssue>> {
    let mut issues = Vec::new();
    if !is_spec(input.spec) {
        issues.push(issue(PackageReason::ValueForm, "spec"));
    }
    let migrations: Vec<_> = input.migrations.iter().map(|m| m.file.clone()).collect();
    let worker = pack(PartName::Worker, &input.worker, &mut issues);
    let assets = pack(PartName::Assets, &input.assets, &mut issues);
    let migrations = pack(PartName::Migrations, &migrations, &mut issues);
    let tools = input.tools.as_ref().map(write_sorted_json);
    if tools == Some(None) {
        issues.push(issue(PackageReason::JsonForm, "tools"));
    }
    if !issues.is_empty() {
        return Err(issues);
    }

    let named: BTreeSet<_> = input
        .migrations
        .iter()
        .filter(|migration| migration.phase == Some(MigrationPhase::Contract))
        .map(|migration| migration.file.path.as_ref())
        .collect();
    let phase_of = |file: &PackageFile<'_>| match stated_phase(file.bytes) {
        Stated::Phase(MigrationPhase::Contract) => MigrationPhase::Contract,
        _ if named.contains(file.path.as_ref()) => MigrationPhase::Contract,
        _ => MigrationPhase::Expand,
    };
    let mut build = input.build;
    build.cleared = build.cleared.and_then(listed);
    if let Some(cleared) = &mut build.cleared {
        cleared.sort_by(|a, b| a.digest.cmp(&b.digest));
    }
    let mut marks = input.marks;
    marks.sort_by(mark_order);
    let config = PackageConfig {
        name: input.name.to_owned(),
        version: input.version.to_owned(),
        form: input.form,
        spec: digest_of(input.spec),
        commit: input.commit.map(str::to_owned),
        build,
        marks: listed(marks),
        worker: worker.as_ref().map(|(archive, files)| ArchiveFacts {
            files: files.len(),
            bytes: archive.len(),
        }),
        assets: assets.as_ref().map(|(archive, files)| FileList {
            bytes: archive.len(),
            files: files
                .iter()
                .map(|file| AssetFacts {
                    path: file.path.to_string(),
                    size: file.bytes.len(),
                    digest: digest_of(file.bytes),
                    media_type: media_type_of(&file.path).to_owned(),
                })
                .collect(),
        }),
        migrations: migrations.as_ref().map(|(archive, files)| FileList {
            bytes: archive.len(),
            files: files
                .iter()
                .map(|file| MigrationFacts {
                    path: file.path.to_string(),
                    size: file.bytes.len(),
                    digest: digest_of(file.bytes),
                    phase: phase_of(file),
                })
                .collect(),
        }),
        image: input.image.map(str::to_owned),
    };
    issues.extend(config_issues(&config));
    issues.extend(content_issues(
        &config,
        files_of(worker.as_ref()),
        files_of(assets.as_ref()),
        files_of(migrations.as_ref()),
    ));
    let bytes = write_config(&config).filter(|_| issues.is_empty());
    let Some(bytes) = bytes else {
        if issues.is_empty() {
            issues.push(issue(PackageReason::JsonForm, "config"));
        }
        return Err(issues);
    };

    let stored = [
        (PartName::Spec, Some(input.spec.to_vec())),
        (PartName::Worker, worker.map(|(archive, _)| archive)),
        (PartName::Assets, assets.map(|(archive, _)| archive)),
        (PartName::Migrations, migrations.map(|(archive, _)| archive)),
        (PartName::Tools, tools.flatten()),
    ];
    let mut blobs = BTreeMap::new();
    let mut store = |part, bytes: Vec<u8>| {
        let (digest, size) = (digest_of(&bytes), bytes.len());
        blobs.insert(digest.clone(), bytes);
        PackagePart { part, digest, size }
    };
    let head = store(PartName::Config, bytes);
    let layers = stored.into_iter();
    let layers: Vec<_> = layers
        .filter_map(|(part, bytes)| Some(store(part, bytes?)))
        .collect();
    let manifest = write_manifest(&head, &layers)
        .ok_or_else(|| vec![issue(PackageReason::JsonForm, "manifest")])?;
    Ok(WrittenPackage {
        head: PackageHead {
            digest: digest_of(&manifest),
            size: manifest.len(),
            config,
        },
        manifest,
        blobs,
    })
}

/// One file as the configuration states it.
type Fact<'a> = (&'a str, usize, &'a str);

/// Read a package that nobody has checked yet. Start with the digest that was signed or written down,
/// fetch the parts that `read_manifest` lists, and pass them by their digest. Nothing is accepted
/// that differs from what the digest covers.
pub fn read_package<'a>(
    digest: &str,
    manifest: &[u8],
    blobs: &'a BTreeMap<String, Vec<u8>>,
) -> Result<PackageContent<'a>, PackageIssue> {
    let mut stored: BTreeMap<PartName, &'a [u8]> = BTreeMap::new();
    for part in read_manifest(digest, manifest)? {
        let bytes = blobs.get(&part.digest);
        let bytes = bytes.ok_or_else(|| issue(PackageReason::PartMissing, part.part.name()))?;
        if bytes.len() != part.size || digest_of(bytes) != part.digest {
            return Err(issue(PackageReason::NotAsStated, part.part.name()));
        }
        stored.insert(part.part, bytes);
    }
    let get = |part| stored.get(&part).copied();
    let config = get(PartName::Config).and_then(read_config);
    let config = config.ok_or_else(|| issue(PackageReason::JsonForm, "config"))?;
    if let Some(found) = config_issues(&config).into_iter().next() {
        return Err(found);
    }
    let spec = get(PartName::Spec).unwrap_or_default();
    if config.spec != digest_of(spec) {
        return Err(issue(PackageReason::NotAsStated, "spec"));
    }
    if !is_spec(spec) {
        return Err(issue(PackageReason::ValueForm, "spec"));
    }

    let unpack = |part: PartName, bytes: Option<usize>, count: usize, facts: &[Fact<'_>]| {
        let (archive, bytes) = match (get(part), bytes) {
            (Some(archive), Some(bytes)) => (archive, bytes),
            (None, None) => return Ok(Vec::new()),
            _ => return Err(issue(PackageReason::NotAsStated, part.name())),
        };
        let stated = ArchiveFacts {
            files: count,
            bytes,
        };
        let rules = ArchiveRules {
            code: part == PartName::Worker,
        };
        let files = read_archive(archive, stated, rules).map_err(|found| inside(part, &found))?;
        let same = |(file, fact): &(&PackageFile<'_>, &Fact<'_>)| {
            (file.path.as_ref(), file.bytes.len()) == (fact.0, fact.1)
                && digest_of(file.bytes) == fact.2
        };
        match files.iter().zip(facts).find(|pair| !same(pair)) {
            Some((file, _)) => {
                let path = format!("{}/{}", part.name(), file.path);
                Err(issue(PackageReason::NotAsStated, &path))
            }
            None => Ok(files),
        }
    };
    let worker = config.worker.map(|facts| (facts.bytes, facts.files));
    let (bytes, count) = worker.unzip();
    let worker = unpack(PartName::Worker, bytes, count.unwrap_or_default(), &[])?;

    let list = config.assets.as_ref();
    let facts = list.iter().flat_map(|list| &list.files);
    let facts: Vec<Fact<'_>> = facts.map(|f| (&*f.path, f.size, &*f.digest)).collect();
    let bytes = list.map(|list| list.bytes);
    let assets = unpack(PartName::Assets, bytes, facts.len(), &facts)?;

    let list = config.migrations.as_ref();
    let facts = list.iter().flat_map(|list| &list.files);
    let facts: Vec<Fact<'_>> = facts.map(|f| (&*f.path, f.size, &*f.digest)).collect();
    let bytes = list.map(|list| list.bytes);
    let migrations = unpack(PartName::Migrations, bytes, facts.len(), &facts)?;

    let found = content_issues(&config, &worker, &assets, &migrations);
    if let Some(found) = found.into_iter().next() {
        return Err(found);
    }
    let tools = get(PartName::Tools).map(read_sorted_json);
    if tools == Some(None) {
        return Err(issue(PackageReason::JsonForm, "tools"));
    }
    Ok(PackageContent {
        head: PackageHead {
            digest: digest.to_owned(),
            size: manifest.len(),
            config,
        },
        spec,
        worker,
        assets,
        migrations,
        tools: tools.flatten(),
    })
}
