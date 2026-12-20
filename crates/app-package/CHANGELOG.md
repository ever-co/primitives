# Changelog

## 0.3.1

A migration whose mark has a blank before the colon, as in `-- ever : contract`, is refused as `migration_mark`. It passed as a plain comment, so the migration counted as `expand`.

## 0.3.0

Add whole packages: a writer that gives the same manifest and digest for the same files, and a reader that checks every byte and every field of the configuration against the digest.

Archives with a path into `.git`, or its short name `git~1` on Windows, are refused as `path_reserved` now, by the writer and the reader. Control characters from U+0080 to U+009F in a path are refused as `path_form`.

## 0.2.0

Add the media types of static files, a reader for the manifest of a package, and an index over several forms of one app.

## 0.1.0

Initial release. Reproducible archives with strict path rules, and JSON in one sorted form.
