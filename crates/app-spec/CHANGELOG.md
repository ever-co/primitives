# Changelog

## 0.9.0

The codes of the text are in the list: `file_too_large`, `yaml_syntax`, `duplicate_key` and `yaml_alias_limit`, each with its level and sentence, beside `invalid_type` and `out_of_range`, which the text shares with the document. A reader of the text gives them; `check_document` gives none. A new text example holds a place that is too deep and a broken syntax after it: the whole text comes first, so it is refused with `yaml_syntax` at `""`. Another nests 300 lists in flow, which is YAML: it is refused with `out_of_range` at the list on level 129.

To upgrade: if your product has its own table of codes or sentences, add these four. A reader of the text that finds a place that is too deep reads on to the end for the syntax. If its parser then stops at a nesting limit of its own, with no broken syntax before, the place that is too deep is the answer.

## 0.8.0

Read the document with types: `read_document` gives an `AppDocument`. The types of both languages are written from the JSON schema, so they have the same fields, and a test finds a schema that was changed without them.

## 0.7.0

List the rights that a document asks for, such as public routes and files, models, connections and hosts, and compare them with those that a person gave. Each line says whether it is new or wider, so that a person is asked only for that, and a version that asks for more can run with its old rights until then. Two new codes say so: `rights_waiting` and `preview_rights_withheld`.

To upgrade: if your product has its own table of codes or sentences, add these two. `check_document` gives none of them.

## 0.6.0

Add the codes with which an app is compared with what a target offers, and the new function `issue_of`, which builds an issue from a code. `check_document` itself gives none of these codes.

To upgrade: if your product has its own table of codes or sentences, add the ten new ones from `target_excluded` to `service_unavailable`.

## 0.5.0

Put the changes for a target and an environment into a document with `resolve_document`, with the origin of each changed value, and check a document for such a place. An entry of a change that the document does not have is `override_unknown_name`. A setting that is a secret in the document stays one in every environment, also when the entry there forgets to say so. `secret: false` there is `environment_shows_secret`, and a `value` there is `secret_in_document`.

To upgrade: `AppFacts` has the new field `place`. Set it to `AppPlace::default()` to have the document judged as it stands. An app with the form `static` can no longer have `events.listens`, `mail.receives`, `tools.mcp` or the `consumer` of a queue, because files answer no call.

## 0.4.0

Add the rules of version 2 that need nothing but the document: what each form of an app can have, how wide a public route may be, who may open an environment, a reason for everything a person is asked for, secrets, names that are taken already, and needs that are there twice. The categories in which people find an app are data now and come with the crate.

To upgrade: `AppFacts` has the new field `has_description`. Set it to `None`, or to a function that knows which models, connections and hosts your product describes itself. Documents of version 2 have more issues, and two codes are others there: a setting with `secret: true` and a `value` is `secret_in_document` instead of `literal_secret_value`, and a name that starts with `EVER_WORKS_` is `reserved_name` instead of `reserved_env_name`. An app with the form `worker` or `static` needs the block with the same name.

A document of version 1 has one new warning, `reserved_name`, for a setting or a component with a name of the platform such as `EVER_APP_URL`. It stays valid.

## 0.3.0

Check where the value of a setting comes from: the references in `from` and `template`, what they need, secrets that come with them, the phase in which a setting is there, circles and depth. Check that a generated value passes `validate`, that a call signs in with a secret, and which settings a build and the public address use. All rules of version 1 are in this crate now.

To upgrade: expect more issues for the same document. `AppParam` has the new variant `Flag`, because a `fix` can have `true` as its value. Set `matches_pattern` in `AppFacts` to have the regular expressions judged, or `None`.

The crate no longer asks for the class of a licence that is an empty text. `@ever-co/app-spec` never did.

Readers of version 1 so far answered some documents in another way:

- The three samples of a generated value are other ones, and they start with different kinds of characters. `^[0-9]` for a value of the kind `hex` is refused now, because only some of the values pass.
- In a chain of templates that is too long only the place where it goes wrong has an issue, not everything above it.

## 0.2.0

Add the rules between fields: components and their ports, names, settings, build arguments, the original repository, amounts, schedules, images, licences and keys. Some rules need to know more than the document, so the check takes facts from the caller. Add a function that says whether a setting is a secret.

To upgrade: pass the facts as second argument, `check_document(&document, AppFacts::default())`, and expect more issues for the same document. A schedule that is not valid has the code `cron_invalid` instead of `pattern`, and the repository of a foreign template `blueprint_repo_outside_org`.

Readers of version 1 so far accepted some documents that are refused now:

- A number in a schedule has only digits. `+5`, `5.0`, `1e1`, `0x5` and a third part as in `1-12-35` or `0/2/3` are `cron_invalid`.
- `upstreamSync.schedule` is `schedule_too_frequent` on every day that exists, also when that day comes only once a year or less, as in `0,30 3 29 2 *`. The rule always said so.

A path is also refused when it writes the folder of Git as `git~1`, or with blanks, dots or a colon behind it.

## 0.1.0

Initial release. The schema of the document in its versions 1 and 2, a check of its form, and stable codes with English sentences.

A path in the repository with a drive letter, with a control character or into `.git` in another letter case is refused in documents of version 1 too. Earlier readers of that version accepted it.
