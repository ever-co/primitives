# Changelog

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
