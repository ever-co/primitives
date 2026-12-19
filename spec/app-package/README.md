# App package

A package holds the files of a built web app. Two programs that pack the same files must give the same bytes, so that one digest names them. A reader trusts nothing in a package that it has not checked.

The examples write bytes as a list: a text stands for its UTF-8 bytes, a number for that many zero bytes, and `hex` for anything else.

## Manifest

A package is stored in an ordinary registry as an OCI image manifest, a configuration and up to five other parts. The digest of the manifest is the name of the package.

| Part | Media type | Content |
| --- | --- | --- |
| `config` | `application/vnd.ever.app.v1+json` | The configuration |
| `spec` | `application/vnd.ever.app.spec.v2+yaml` | The document that describes the app |
| `worker` | `application/vnd.ever.app.worker.v1.tar` | An archive of code |
| `assets` | `application/vnd.ever.app.assets.v1.tar` | An archive of static files |
| `migrations` | `application/vnd.ever.app.migrations.v1.tar` | An archive of migrations |
| `tools` | `application/vnd.ever.app.tools.v1+json` | A list of tools in sorted JSON |

`config` and `spec` are always there. The parts stand in this order, each at most once, and the manifest has no other field than `schemaVersion`, `mediaType`, `config` and `layers`. A part has `mediaType`, `digest` and `size` and nothing else. A digest is written as `sha256:` and 64 digits in lower case. Manifest and index are sorted JSON. A reader compares the digest first. The [examples](vectors/index.json) show what it refuses.

## Index

The packages of one app in several forms (`worker`, `static`, `container`) are bound by an OCI image index, in the order of preference. The annotation `co.ever.app.form` names the form of each package. Each form is there at most once. All packages have the same `name`, `version`, `commit` and `spec` in their configuration, where `spec` is the digest of the document.

## Media types

The media type of a static file follows from the ending of its path, as listed in the [examples](vectors/index.json). Any other ending gives `application/octet-stream`.

## Archive

[Archives](vectors/archives.json) have the `ustar` form without compression.

1. Each entry is one ordinary file. There are no entries for folders, links, devices or extensions.
2. Entries are sorted by the bytes of their path. No path is there twice.
3. An entry has type `0`, mode `0000644`, user, group, both device numbers and time zero, and no names of an owner and no target of a link. Numbers are octal digits with leading zeros and end with a zero byte. The checksum has six digits, a zero byte and a space. Every other byte of the head is zero.
4. The content is filled up with zero bytes to a multiple of 512 bytes.
5. Two blocks of 512 zero bytes end the archive. Nothing follows them.
6. An archive of code holds only ASCII. The only other content allowed there is a WebAssembly module, which begins with the bytes `00 61 73 6d`.

A reader refuses everything that is not exactly in this form. It is told how many files and bytes there must be, and refuses any other number. It compares each head with the only one that the path and the size allow, so nothing can hide in it.

## Paths

[Paths](vectors/paths.json) are UTF-8 text with `/` between their segments. These are refused:

| Reason | Path |
| --- | --- |
| `path_absolute` | It starts with `/`. |
| `path_outside` | It has a segment `..`. |
| `path_form` | It is empty, has an empty segment or a segment that ends with a dot or a space, or it has a backslash, a control character, one of `< > : " \| ? *`, or a character without a meaning in Unicode 17. |
| `path_reserved` | A segment is the name of a device on some system, in any letter case and with any ending: `con`, `prn`, `aux`, `nul`, `conin$`, `conout$`, and `com` or `lpt` with one digit from 1 to 9 or one of `¹ ² ³`. |
| `path_too_long` | It has more than 255 bytes or cannot be split. |
| `path_twice` | Another path is the same, differs only in letter case or Unicode form, or lies below it as if it were a folder. |

They are checked in this order. For the last one, both paths are brought to the composed form, then to lower case, to upper case and to lower case again, and composed again. With lower case as the last step the answer for a letter does not change when a later version of Unicode gives it a capital.

Only Unicode 17 counts, whatever version a runtime knows. [characters.json](characters.json) holds its characters with a meaning, taken from the Unicode Character Database: lengths of runs from U+0000 on, where runs with and without a meaning take turns and the first one has a meaning. Surrogates count as characters without one. A path with a character outside of it is refused, and is compared with others as it is.

A path of at most 100 bytes stands whole in the name. A longer one is split at its last `/` that leaves at most 155 bytes before it and between 1 and 100 bytes after it.

## Issues

The code of an issue is `path_too_long`, `not_ascii` or, for every other reason, `package_unsafe`. Besides the reasons above there are `not_a_file` for an entry of another type, `not_as_stated` for another number of files or bytes, and `archive_form` for everything else.

A manifest or an index that is not in its one form is `json_form`, one with another digest is `not_as_stated`. The writer of an index gives `part_missing` without any package, `not_one_app` with the name of each field that differs, `form_twice` with the form, and `json_form` when a digest or a size is not well formed.

A writer gives all issues, sorted by path and then in the order of the paths table, `archive_form`, `not_ascii`. A reader gives the first one. It looks at the number of bytes, then at the entries in their order, then at the end and the number of files, then at paths that are there twice in another spelling, then at the content.

## Sorted JSON

[Values](vectors/json.json) are written in UTF-8 without any space between them. Keys stand in the order of their UTF-16 code units. Numbers and text are written as ECMAScript writes them. A list keeps its order.

A number must be finite, and no whole number may lie beyond 9,007,199,254,740,991 in either direction. A fraction such as 0.1 is allowed. A value may have at most 64 levels of lists and objects. Text with half of a surrogate pair is refused.

A reader accepts a text only if writing its value again gives the same bytes. This refuses spare space, another order, a key that is there twice and a number or an escape in another notation.
