# The document of an app

A repository describes its web app in one document. [schema.json](schema.json) has its fields, [rules.json](rules.json) has the codes of issues with their level, parameters and sentence. Both packages carry a copy of these two files. The [examples](vectors/documents.json) change one of four documents at some places and list every issue that must be found. `facts` has what the caller knows: classes of licences by their expression, texts that look like secrets, and two flags. The [sentences](vectors/sentences.json) show issues in English.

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
| `path_outside_repository` | A path in the repository leaves it, starts with a slash or a drive letter (`C:`), has a backslash or a control character (U+0000 to U+001F, U+007F to U+009F), or leads into the folder of Git: a part is `.git`, or its short name `git~1`, in any letter case, followed by any number of blanks and dots, and then by the end of the part or a colon. |
| `unknown_field` | The block does not have this field. `closest` names the field that is written most alike. |
| `unknown_field_newer_version` | The same in a document with a newer version, as a warning. |
| `override_not_allowed` | A target or an environment cannot change this field. |
| `needs_spec_version_2` | A field of version 2 in a document of version 1. |
| `newer_version_not_effective` | The document has a version that this reader does not know. |

The codes of the rules below belong here too. An issue never repeats a value of the document. It may name a field.

A text that is too short or too long gives only `out_of_range`. Entries of a list beyond its limit are judged too.

`closest` is the field with the smallest edit distance, where a letter that is added, left out or changed counts one. Upper and lower case of ASCII letters are the same. At most a third of the letters of the field, rounded up, may differ. Of several the first one in the order of the characters counts. Only the first 200 issues of the sorted list can have `closest`.

Issues are sorted by level (`error`, `warning`, `info`), then by path, then by code. Paths are compared step by step. An empty step comes first, then a step that has only digits, and of two such steps the shorter one comes first, then the one with the smaller number. Everything else is compared by its characters. A shorter path comes first.

## Rules between fields

These rules hold in both versions, `exactly_one_of` only in version 2. They judge the app itself and not yet what a target or an environment changes. A value that already has an issue is unknown to them: no rule reports it again or guesses what was meant. Some rules need a fact from the caller and are silent without it.

| Code | Found when |
| --- | --- |
| `web_component_needs_port`, `worker_port_forbidden` | A component with the role `web` has no `port`, or one with the role `worker` has one. |
| `worker_probe_without_port` | A probe of a `worker` without a port uses `tcp`. |
| `strategy_requires_components`, `components_require_strategy` | `build.strategy` is there and is not `none`, but there is no component, or the other way round. Only for an app that runs as containers: `runtime.form` is `container` or is not there. |
| `primary_component_invalid` | `domains.primaryComponent` is not a component with the role `web`, or is missing although there are two of them. `count` is there only in the second case. |
| `duplicate_name` | A name stands twice in `components`, `env`, `jobs`, `cron`, `smoke` or `checks`. `other` is the place of the first one. A setting that generates a pair of keys also takes its own name with `_PUBLIC` at the end. |
| `env_source_count` | A setting does not have exactly one of `value`, `from`, `template`, `generate` and `prompt`. `found` names those that are there. |
| `literal_secret_value`, `generated_not_secret` | A setting with `secret: true` has a `value`, or one with `generate` says `secret: false`. |
| `literal_secret_in_build_args` | A build argument with a value has a name with `SECRET`, `TOKEN`, `PASSWORD`, `PASSWD`, `PRIVATE`, `CREDENTIAL`, `APIKEY` or `API_KEY`, or the caller says that the value looks like a secret. |
| `prompt_example_secret` | The caller says that the example looks like a secret. |
| `upstream_pr_approval_required` | `upstreamPullRequests.requireApproval` is `false`. |
| `upstream_forbidden_for_link`, `upstream_sync_requires_upstream` | `source.relation` is `link` and there is `source.upstream` or `upstreamSync`. |
| `upstream_prs_require_fork` | `upstreamPullRequests.enabled` is `true` and `source.relation` is not `fork`. |
| `component_ref_unknown` | `component` of a job, a schedule or a smoke test is no component. For a smoke test it must have the role `web`. |
| `http_job_requires_web_component` | A job or a schedule with `http` names a `worker`, or names none and the app has no component with the role `web`. The second case only for an app that runs as containers. |
| `out_of_range` | Processor time below `10m` or above `64`, memory below `64Mi` or above `256Gi`, a volume below `100Mi` or above `500Gi`, memory of a build below `1Gi` or above `64Gi`. |
| `limit_below_request` | `cpuLimit` is below `cpu`, or `memoryLimit` below `memory`. |
| `volume_replicas` | A component has volumes and more than one copy. |
| `image_not_pinned` | `build.strategy` is `image` and the image has no digest. A warning, unless the caller wants an error. |
| `advisory_check` | A check has `required: false`. |
| `cron_invalid` | A schedule is not written as described below. |
| `schedule_too_frequent` | `upstreamSync.schedule` can run more than once in an hour. |
| `reserved_env_name` | The name of a setting starts with `EVER_WORKS_`. |
| `license_declared_mismatch` | `license.class` is `green`, and the caller knows the licence by another class, which is `class`. |
| `keypair_format_unsupported` | `base64url-raw` is used for another type than `ed25519` or `ec-p256`. |
| `keypair_password_invalid` | `reason` is `missing`, `itself`, `unknown_name`, `not_secret`, `not_generated`, or `other_format` for a password beside another format than `pkcs12`. |
| `sourceOfferMissing` | The caller says that the repository is not public, and `license.sourceOfferUrl` is missing. With `source.relation: link` only if `license.spdx` has a licence whose id starts with `AGPL-`, in any letter case, because the linked repository is the original itself. |
| `public_bucket_undeclared` | A bucket in `publicBuckets` is not in `buckets`. |
| `blueprint_repo_outside_org` | The repository of the template belongs to somebody else. |
| `exactly_one_of` | Both or none of two fields are there: `command` and `http` of a job or a schedule, `http` and `tcp` of a probe, `value` and `fromEnv` of a build argument. `found` is `both` or `neither`. |

### Schedules

A schedule has five fields with blanks between them: minute (0 to 59), hour (0 to 23), day (1 to 31), month (1 to 12) and weekday (0 to 7, where 0 and 7 are Sunday). A field is a list with commas. An entry is `*`, a number, or a range such as `1-5`, and may have a step such as `*/10`. A number with a step, such as `5/10`, starts a range to the end. A number has only the digits `0` to `9`. Months and weekdays may have their first three English letters instead, in any letter case. An empty entry of a list is ignored when there is another one.

A schedule can run more than once in an hour when it names two or more minutes and one of its days exists: `0,30 3 31 2 *` never runs, but 29 February counts. A weekday other than `*` always exists.

### Secrets

A setting of `env` is a secret when it has `generate`, or when it has `secret` with anything but `false`. A reader must not look at `secret` alone, because a generated value is a secret without saying so. The [examples](vectors/documents.json) under `settings` show this.
