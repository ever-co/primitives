# ever-app-spec

Check the document with which a repository describes its web app: how the app is built, how it runs, what it needs and who may open it. The crate has no I/O. It takes the document as a YAML or JSON parser has read it, and gives a list of issues. The same document gives the same list in `@ever-co/app-spec`, on the [shared examples](https://github.com/ever-co/primitives/tree/develop/spec/app-spec).

```rust
use ever_app_spec::{AppFacts, AppIssueCode, check_document};
use serde_json::json;

let document = json!({
    "kind": "app",
    "spec": { "appSpecVersion": 2, "access": { "default": "members" }, "componets": [] },
});
let issues = check_document(&document, AppFacts::default());
assert_eq!(issues.len(), 1);
assert_eq!(issues[0].code, AppIssueCode::UnknownField);
assert_eq!(issues[0].path, "/spec/componets");
assert_eq!(issues[0].to_string(), "`componets` is not known here. Did you mean `components`?");
```

An issue has a stable `code`, a `level`, a JSON Pointer as `path` and named `params`. It never repeats a value of the document, because a value may be a secret. Errors come first, then everything in the order of the paths. A document without an `Error` keeps every rule of this crate. `fix`, where it is there, is one change that settles the issue: write `value` at `path`.

`to_string` gives an English sentence. For another language translate the messages of `app_rules` and put the `params` in.

## Versions

A document without `spec.appSpecVersion` has version 1 and keeps its meaning. A field of version 2 in it is the error `needs_spec_version_2`. A document with a version that this crate does not know gets `newer_version_not_effective`, and its unknown fields are only warnings, so that a person can still read it. `app_spec_version_of` gives the version that a document states.

## What only you know

Some rules need more than the document. Pass what you know in `AppFacts`, and leave out what you do not know: its rule is then silent.

```rust
use ever_app_spec::{AppFacts, AppIssueCode, AppPlace, check_document};
use serde_json::json;

let class = |spdx: &str| (spdx == "AGPL-3.0-only").then(|| "amber".to_owned());
let facts = AppFacts {
    repository_is_public: Some(true),
    license_class: Some(&class),
    looks_secret: Some(&|text| text.starts_with("sk_")),
    require_pinned_image: true,
    matches_pattern: None,
    has_description: None,
    place: AppPlace::default(),
};
let document = json!({
    "kind": "app",
    "spec": { "license": { "spdx": "AGPL-3.0-only", "class": "green" } },
});
let issues = check_document(&document, facts);
assert_eq!(issues[0].code, AppIssueCode::LicenseDeclaredMismatch);
```

A person is asked before an app may use a model, a connection to another service or a host. The document says why in `purpose`. Give `has_description` if your product has its own sentence for some of them, so that the document needs none there.

## The document with types

`read_document` gives the document as an `AppDocument`, so that your code reads fields and not JSON values. The result is the same as in TypeScript.

```rust
use ever_app_spec::{AppNeedKind, AppSqlEngine, read_document};
use serde_json::json;

let document = json!({ "kind": "app", "spec": {
    "appSpecVersion": 2,
    "needs": [{ "name": "db", "type": "sql", "engines": ["sqlite"], "purpose": "Keeps the notes." }],
} });
let app = read_document(&document).expect("the document was checked");
for need in app.spec.needs.iter().flatten() {
    if let AppNeedKind::Sql(sql) = &need.kind {
        assert_eq!((need.name.as_str(), &sql.engines[..]), ("db", &[AppSqlEngine::Sqlite][..]));
    }
}
```

The notes of the author and keys for other readers are left out, so nothing can act on them. A field that the document does not have is `None` here: the types have no defaults. There is no result if a value has a wrong form or if the document has a newer version. Other mistakes do not matter to it, so call `check_document` first.

## Targets and environments

A document can say what is different on a target and in an environment. `resolve_document` puts these changes in. Those of the environment come last and win, but a setting that is a secret in the document stays one. `origins` tells where each changed value comes from, so that a page can show it.

```rust
use ever_app_spec::{AppFacts, AppPlace, check_document, origin_of, resolve_document};
use serde_json::json;

let document = json!({ "kind": "app", "spec": {
    "appSpecVersion": 2,
    "env": [{ "name": "GREETING", "value": "Hello" }],
    "environments": { "staging": { "env": [{ "name": "GREETING", "value": "Hello tester" }] } },
} });
let place = AppPlace { target: Some("node"), environment: Some("staging") };
assert!(check_document(&document, AppFacts { place, ..AppFacts::default() }).is_empty());

let there = resolve_document(&document, place);
assert_eq!(there.document["spec"]["env"][0]["value"], "Hello tester");
let origin = origin_of(&there.origins, "/spec/env/0/value");
assert_eq!(origin, "/spec/environments/staging/env/0/value");
```

A document that is correct as it stands can be wrong at a place. Check it without a place when somebody edits it, and with a `place` for each place where the app runs. The issues name places of the document itself.

What a person has set in your product comes after both. Your product puts it in, because only it knows these values.

## Rights

An app has only the rights that a person gave it. `rights_of` lists what a document asks for, and `compare_rights` says what is new against the rights that were given:

```rust
use ever_app_spec::{AppPlace, RightChange, compare_rights, hash_rights, keep_rights, rights_of};
use serde_json::json;

let old = json!({ "kind": "app", "spec": { "appSpecVersion": 2 } });
let given = rights_of(&old, AppPlace::default());
let new = json!({ "kind": "app", "spec": { "appSpecVersion": 2, "mail": { "sends": true } } });
let wanted = rights_of(&new, AppPlace::default());

let lines = compare_rights(Some(&given), &wanted);
let needs_person = |change| matches!(change, RightChange::Added | RightChange::Wider);
let asked = lines.iter().filter(|line| needs_person(line.change));
let asked: Vec<_> = asked.map(|line| line.right.clone()).collect();
assert_eq!(asked[0].to_string(), "The app may send mail.");
let hash = hash_rights(&asked); // keep it with the question

assert_eq!(keep_rights(Some(&given), &wanted, &[]), given); // before the answer
assert_eq!(keep_rights(Some(&given), &wanted, &asked), wanted); // after a yes to all lines
# assert_eq!(hash.len(), 71);
```

- A line has the `change` (`Added`, `Wider`, `Narrower`, `Removed` or `Same`), the `right` and an English `sentence`. Only what is `Added` or `Wider` needs a person. Show the `purposes` as words of the author, beside the sentence.
- Keep the rights that were given as JSON, for each app and environment. For a new app give `None`: it starts for the members of the workspace.
- `keep_rights` gives what counts now: what was given and is still asked for, and everything that somebody said yes to. So a version that asks for more can run at once with its old rights. Use the code `rights_waiting` to say so.
- `access` stays as it was decided, also when the document asks for fewer people. That line is a proposal.
- Nobody asks your gateway for the files of a public bucket. So keep a place for files closed while its line of the kind `public_files` waits.
- Do not make a version live while its line of the kind `sign_in` waits. Until the answer the app has the mode `identity`, and a version that only knows its new way to sign in would let nobody in. Keep the running version until a person answers.
- `hash_rights` binds a yes to exactly what a person saw. To remember a line that was refused, hash its right without the `purposes`: other words are no reason to ask again.
- `preview_rights` takes away what a preview must not have if nobody vouches for its source, such as a pull request from a stranger. Never give such a preview data of production either.

`access.default` in a document is a proposal as well. A product must not open the app to everybody because the document says so.

## Regular expressions

`validate.pattern` is a regular expression from the document. An expression that looks around (`(?=a)`) or repeats what it found (`\1`) is always refused. Everything else needs an engine, and you choose it, so that the check and your form judge alike. Give a function as `matches_pattern`, with `None` for an expression that the engine cannot read. Use an engine that always ends in good time, such as the crate `regex`, because the author of the document chooses the expression.

A generated value must pass the expression too. The check tries three samples. They are always the same, so the answer is too.

## Secrets

`is_secret_setting` says whether an entry of `env` is a secret. Never read its field `secret` alone: a generated value is a secret without saying so, and a page that hides only `secret: true` would show it. A setting that takes a secret from somewhere else, such as `from: deps.postgres.url`, has to say `secret: true` itself. The check asks for it.

## Scope

This crate judges the document alone. Whether a target can run the app, for example whether it has the kind of database that the app needs, is answered by `ever-app-capability`.

`source` may be missing. A product that needs to know where an app comes from has to ask for it.

Limit the size of the file and the number of YAML aliases before you parse it. A reader of the text refuses it as [the rules of the text](https://github.com/ever-co/primitives/tree/develop/spec/app-spec#the-text) say, with their codes: `file_too_large`, `yaml_syntax`, `duplicate_key` and `yaml_alias_limit` are in the list with their sentences, beside `invalid_type` and `out_of_range`. Only `kind`, `name`, `title` and `spec` are judged, other keys beside them belong to other readers. Fields that start with `x-` are never judged, so nothing may act on them. This also holds for a name of an environment or of a language: `x-prod` is a note of the author and no environment. Use `environments_of` instead of reading `environments` yourself.

Check every path again when you open the file, after links are followed. This crate cannot see where a link leads.

`APP_DOCUMENT_SCHEMA` is the JSON Schema as text, for editors. The keywords `x-since`, `x-code` and `x-unknown` are its own, other validators ignore them. `APP_CATEGORIES` has the categories in which people find an app.
