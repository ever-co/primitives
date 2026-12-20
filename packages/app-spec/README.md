# @ever-co/app-spec

Check the document with which a repository describes its web app: how the app is built, how it runs, what it needs and who may open it. The package has no I/O. It takes the document as a YAML or JSON parser has read it, and gives a list of issues. The same document gives the same list in the Rust crate `ever-app-spec`.

```ts
import { checkDocument, describeIssue } from '@ever-co/app-spec';

const issues = checkDocument({
  kind: 'app',
  spec: { appSpecVersion: 2, access: { default: 'members' }, componets: [] },
});
issues.map(issue => [issue.level, issue.path, describeIssue(issue)]);
// [['error', '/spec/componets', '`componets` is not known here. Did you mean `components`?']]
```

An issue has a stable `code`, a `level`, a JSON Pointer as `path` and named `params`. It never repeats a value of the document, because a value may be a secret. Errors come first, then everything in the order of the paths. A document without an `error` keeps every rule of this package. `fix`, where it is there, is one change that settles the issue: write `value` at `path`.

`describeIssue` gives an English sentence. For another language translate the messages of `appRules` and put the `params` in.

## Versions

A document without `spec.appSpecVersion` has version 1 and keeps its meaning. A field of version 2 in it is the error `needs_spec_version_2`. A document with a version that this package does not know gets `newer_version_not_effective`, and its unknown fields are only warnings, so that a person can still read it. `appSpecVersionOf` gives the version that a document states.

## What only you know

Some rules need more than the document. Pass what you know, and leave out what you do not know: its rule is then silent.

```ts
import { checkDocument } from '@ever-co/app-spec';

const classes: Record<string, string> = { MIT: 'green', 'AGPL-3.0-only': 'amber' };
const document = { kind: 'app', spec: { license: { spdx: 'AGPL-3.0-only', class: 'green' } } };
const issues = checkDocument(document, {
  repositoryIsPublic: true,
  licenseClass: spdx => classes[spdx],
  looksSecret: text => text.startsWith('sk_'),
  requirePinnedImage: true,
  matchesPattern: (pattern, text) => engine.find(pattern, text),
});
issues.map(issue => issue.code); // ['license_declared_mismatch']
```

A person is asked before an app may use a model, a connection to another service or a host. The document says why in `purpose`. Give `hasDescription` if your product has its own sentence for some of them, so that the document needs none there.

## The document with types

`readDocument` gives the document as an `AppDocument`, so that your code reads fields and not unknown values. The result is the same as in Rust.

```ts
import { readDocument } from '@ever-co/app-spec';

const app = readDocument(document);
const databases = app?.spec.needs?.filter(need => need.type === 'sql') ?? [];
databases.map(need => need.engines); // AppSqlEngine[][]
```

The notes of the author and keys for other readers are left out, so nothing can act on them. A field that the document does not have is missing here too: the types have no defaults. There is no result if a value has a wrong form or if the document has a newer version. Other mistakes do not matter to it, so call `checkDocument` first.

## Targets and environments

A document can say what is different on a target and in an environment. `resolveDocument` puts these changes in. Those of the environment come last and win, but a setting that is a secret in the document stays one. `origins` tells where each changed value comes from, so that a page can show it.

```ts
import { checkDocument, originOf, resolveDocument } from '@ever-co/app-spec';

const place = { target: 'node', environment: 'staging' };
const issues = checkDocument(document, place);
const { document: there, origins } = resolveDocument(document, place);
originOf(origins, '/spec/components/0/resources/cpu');
// '/spec/environments/staging/components/0/resources/cpu'
```

A document that is correct as it stands can be wrong at a place. Check it without a place when somebody edits it, and with `target` and `environment` for each place where the app runs. The issues name places of the document itself.

What a person has set in your product comes after both. Your product puts it in, because only it knows these values.

## Rights

An app has only the rights that a person gave it. `rightsOf` lists what a document asks for, and `compareRights` says what is new against the rights that were given:

```ts
import { compareRights, hashRights, keepRights, rightsOf } from '@ever-co/app-spec';

const wanted = rightsOf(document, { target: 'node', environment: 'production' });
const lines = compareRights(given, wanted);
const asked = lines.filter(({ change }) => change === 'added' || change === 'wider').map(({ right }) => right);
const hash = await hashRights(asked); // keep it with the question

const now = keepRights(given, wanted); // before the answer
const later = keepRights(given, wanted, asked); // after a yes to all lines
```

- A line has the `change` (`added`, `wider`, `narrower`, `removed` or `same`), the `right` and an English `sentence`. Only what is `added` or `wider` needs a person. Show the `purposes` as words of the author, beside the sentence.
- Keep the rights that were given as JSON, for each app and environment. For a new app give `undefined`: it starts for the members of the workspace.
- `keepRights` gives what counts now: what was given and is still asked for, and everything that somebody said yes to. So a version that asks for more can run at once with its old rights. Use the code `rights_waiting` to say so.
- `access` stays as it was decided, also when the document asks for fewer people. That line is a proposal.
- Nobody asks your gateway for the files of a public bucket. So keep a place for files closed while its line of the kind `public_files` waits.
- Do not make a version live while its line of the kind `sign_in` waits. Until the answer the app has the mode `identity`, and a version that only knows its new way to sign in would let nobody in. Keep the running version until a person answers.
- `hashRights` binds a yes to exactly what a person saw. To remember a line that was refused, hash its right without the `purposes`: other words are no reason to ask again.
- `previewRights` takes away what a preview must not have if nobody vouches for its source, such as a pull request from a stranger. Never give such a preview data of production either.

`access.default` in a document is a proposal as well. A product must not open the app to everybody because the document says so.

## Regular expressions

`validate.pattern` is a regular expression from the document. An expression that looks around (`(?=a)`) or repeats what it found (`\1`) is always refused. Everything else needs an engine, and you choose it, so that the check and your form judge alike. Give `undefined` for an expression that it cannot read. Do not use `RegExp` directly: some expressions keep it busy for years, and the author of the document chooses the expression.

A generated value must pass the expression too. The check tries three samples. They are always the same, so the answer is too.

## Secrets

`isSecretSetting` says whether an entry of `env` is a secret. Never read its field `secret` alone: a generated value is a secret without saying so, and a page that hides only `secret: true` would show it. A setting that takes a secret from somewhere else, such as `from: deps.postgres.url`, has to say `secret: true` itself. The check asks for it.

## Scope

This package judges the document alone. Whether a target can run the app, for example whether it has the kind of database that the app needs, is answered by `@ever-co/app-capability`.

`source` may be missing. A product that needs to know where an app comes from has to ask for it.

Limit the size of the file and the number of YAML aliases before you parse it. A reader of the text refuses it as [the rules of the text](https://github.com/ever-co/primitives/tree/develop/spec/app-spec#the-text) say, with their codes: `file_too_large`, `yaml_syntax`, `duplicate_key` and `yaml_alias_limit` are in the list with their sentences, beside `invalid_type` and `out_of_range`. Only `kind`, `name`, `title` and `spec` are judged, other keys beside them belong to other readers. Fields that start with `x-` are never judged, so nothing may act on them. This also holds for a name of an environment or of a language: `x-prod` is a note of the author and no environment. Use `environmentsOf` instead of reading `environments` yourself.

Check every path again when you open the file, after links are followed. This package cannot see where a link leads.

`appDocumentSchema` is a JSON Schema for editors. The keywords `x-since`, `x-code` and `x-unknown` are its own, other validators ignore them. `appCategories` has the categories in which people find an app.

The [specification](https://github.com/ever-co/primitives/tree/develop/spec/app-spec) has the rules and the examples.
