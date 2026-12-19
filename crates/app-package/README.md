# ever-app-package

Write the files of a built web app so that the same files always give the same bytes, and read such an archive without trusting it. The crate works on bytes in memory. It opens no file and no connection.

```rust
use ever_app_package::{ArchiveFacts, ArchiveRules, PackageFile, read_archive, write_archive};

let files = [PackageFile::new("main.js", b"export default 1;\n"), PackageFile::new("lib/a.js", b"")];
let rules = ArchiveRules { code: true };
let archive = write_archive(&files, rules).unwrap_or_default();

let stated = ArchiveFacts { files: 2, bytes: archive.len() };
let read = read_archive(&archive, stated, rules)?;
assert_eq!(read.iter().map(|file| file.path.as_ref()).collect::<Vec<_>>(), ["lib/a.js", "main.js"]);
# Ok::<(), ever_app_package::PackageIssue>(())
```

`write_archive` names every issue of the input at once, in the order of the paths. `read_archive` stops at the first one. It accepts an archive only if `write_archive` would have written it and if it has the number of files and bytes that you state. Take these numbers from the signed part of the package. Until it answers `Ok`, write nothing to a disk. Then write only below a new empty folder.

An issue has a `code()` for programs and a `reason` that says more. The code is `package_unsafe`, `path_too_long` or `not_ascii`. With `code: true` in the rules every file except a WebAssembly module must be ASCII. The archive is not compressed.

## Manifest and index

```rust
use ever_app_package::{PackageForm, PackageIssue, PackagePart, media_type_of, read_index, read_manifest};

fn parts_of(
    index_digest: &str,
    fetch: impl Fn(&str) -> Vec<u8>,
    form: PackageForm,
) -> Result<Option<Vec<PackagePart>>, PackageIssue> {
    let index = read_index(index_digest, &fetch(index_digest))?;
    let chosen = index.iter().find(|entry| entry.form == form);
    chosen.map(|entry| read_manifest(&entry.digest, &fetch(&entry.digest))).transpose()
}

assert_eq!(media_type_of("css/site.css"), "text/css; charset=utf-8");
```

A package lies in an ordinary registry as a manifest that names its parts by digest. Give the digest that you trust, and fetch the parts only after the manifest has been read. `read_manifest` refuses a manifest with another digest, in another notation or with a part that is not known.

An app may be built in several forms, for example as code for an edge runtime and as a container. `write_index` binds these packages into one index, in the order of preference, and refuses packages of different apps or versions. `media_type_of` gives the media type of a static file from the ending of its path.

## Sorted JSON

```rust
use ever_app_package::{read_sorted_json, write_sorted_json};

let bytes = write_sorted_json(&serde_json::json!({ "name": "notes", "files": 2 }));
assert_eq!(bytes.as_deref(), Some(&br#"{"files":2,"name":"notes"}"#[..]));
assert!(read_sorted_json(br#"{"name":"notes","files":2}"#).is_none());
```

`write_sorted_json` gives one form to each value, so that a digest over it means the value. It answers `None` for a value that readers would not all read alike, such as a number beyond 9,007,199,254,740,991. `read_sorted_json` answers `None` for any text that is not in this form.

The TypeScript package `@ever-co/app-package` gives the same bytes and refuses the same inputs. See the [rules and examples](https://github.com/ever-co/primitives/tree/develop/spec/app-package).
