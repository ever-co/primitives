# The document of an app

A repository describes its web app in one document. [schema.json](schema.json) has its fields, [rules.json](rules.json) has the codes of issues with their level, parameters and sentence. Both packages carry a copy of these two files. The [examples](vectors/documents.json) change one of four documents at some places and list every issue that must be found. The [sentences](vectors/sentences.json) show issues in English.

## Form

1. The document is a block with the block `spec`. Only `kind`, `name`, `title` and `spec` are judged at the top.
2. Every block takes only the fields of the schema. A field that starts with `x-` is allowed everywhere below `spec` and is never judged, so nothing may act on it. This also holds where the fields are names: an environment or a language cannot have a name that starts with `x-`.
3. Types are strict. A whole number may be written with a point and a zero. A text is never read as a number or as `true`. Null is no value.
4. Lengths of texts are counted in Unicode characters.
5. The kind of a need is chosen by its `type`.
6. Blocks and lists below `spec` have at most 12 levels, `spec` being the first. If there are more, only the first block or list on level 13 is reported, in the order of the paths.

## Versions

`spec.appSpecVersion` is a whole number from 1 to 1000. Without it the document has version 1.

1. The fields that came with version 2 have `x-since: 2` in the schema. In a document of version 1 each of them gives `needs_spec_version_2`, and its content is not judged.
2. All fields of version 1 stay valid in version 2.
3. A document with a version above 2 gives `newer_version_not_effective`. It is judged by version 2, and a field that version 2 does not know is a warning.
4. If the statement is not a version, the document is judged by version 2.

## Issues

| Code | Meaning |
| --- | --- |
| `required` | A field is missing. The path names the missing field. |
| `invalid_type` | The value has another type. |
| `invalid_enum` | The value is none of those that are allowed. If it is a number and the same number is allowed as a text, `fix` has the text. |
| `out_of_range` | A number, the length of a text or of a list, or the depth is too small or too large. `depth` is there only for nesting and tells the level of the block. |
| `pattern` | A text does not have its form. |
| `path_outside_repository` | A path in the repository leaves it, starts with a slash or a drive letter (`C:`), has a backslash or a control character (U+0000 to U+001F, U+007F to U+009F), or leads into `.git` in any letter case. |
| `unknown_field` | The block does not have this field. `closest` names the field that is written most alike. |
| `unknown_field_newer_version` | The same in a document with a newer version, as a warning. |
| `override_not_allowed` | A target or an environment cannot change this field. |
| `needs_spec_version_2` | A field of version 2 in a document of version 1. |
| `newer_version_not_effective` | The document has a version that this reader does not know. |

An issue never repeats a value of the document. It may name a field.

A text that is too short or too long gives only `out_of_range`. Entries of a list beyond its limit are judged too.

`closest` is the field with the smallest edit distance, where a letter that is added, left out or changed counts one. Upper and lower case of ASCII letters are the same. At most a third of the letters of the field, rounded up, may differ. Of several the first one in the order of the characters counts. Only the first 200 issues of the sorted list can have `closest`.

Issues are sorted by level (`error`, `warning`, `info`), then by path, then by code. Paths are compared step by step. An empty step comes first, then a step that has only digits, and of two such steps the shorter one comes first, then the one with the smaller number. Everything else is compared by its characters. A shorter path comes first.
