# ever-app-capability

Find out whether a web app can run on a target such as a server, a cluster or an edge cloud, before anything is installed. The app says what it needs in its document, the target says what it offers in a report. The crate compares the two. It has no I/O, and the TypeScript package `@ever-co/app-capability` gives the same answer.

```rust
use ever_app_capability::{CapabilityReport, ComparisonOptions, compare_with_target};
use serde_json::json;

let document = json!({
    "kind": "app",
    "spec": { "appSpecVersion": 2, "needs": [{ "name": "db", "type": "sql", "engines": ["postgres"] }] },
});
let edge: CapabilityReport = serde_json::from_value(json!({
    "target": "edge-1", "kind": "edge-cloud", "forms": ["container"],
    "needs": { "sql": { "available": true, "engines": ["sqlite"] } },
}))?;
let server: CapabilityReport = serde_json::from_value(json!({
    "target": "server-1", "kind": "node", "forms": ["container"],
    "needs": { "sql": { "available": true, "engines": ["postgres", "mysql"] } },
}))?;
let options = ComparisonOptions { others: &[server], ..ComparisonOptions::default() };
let found = compare_with_target(&document, &edge, options);
assert_eq!(
    found.issues[0].to_string(),
    "This target has none of the engines that the app works with. It has: sqlite.",
);
assert_eq!(found.fits, ["server-1"]);
# Ok::<(), serde_json::Error>(())
```

## Report

The driver of a target writes a report about its target: the forms that run there, the needs it offers with their engines, versions and limits, the plan, and the services of the platform. What is not in a report is not offered. Only a limit that is missing does not exist. Read a stored report with `serde`. It is refused if a field has a wrong type. Then nothing is known about the target, so do not say that the app fits there. Fields that this crate does not know are kept in `other`, also when the report is written again.

`kind` is `edge-cloud`, `kubernetes`, `node`, `local` or another name. The document can change fields for a kind, and it can exclude one.

Do not compare an old report. A cloud changes its limits, so make a new report when a person looks and again before the app is installed.

## Answer

- `issues` has the codes and sentences of `ever-app-spec`, with places of the document. A `warning` says that the app runs, but a part of it does not, such as its mail.
- `form` is the first form of the app that the target runs.
- `needs` says for each need what happens: `new` is made by the target, for `external` the person gives the address of an own one, and `off` means that the app works without it. Ask the person before you take `external` or `off`.
- `fits` names the other targets that can run the app. It is empty if this one can.

## An app that is installed

Compare again before every change, because reports and documents change. Give what the app has as `settled`: the `needs` of the comparison with which it was installed. Then the app keeps its database and its own resources. If something does not fit any more, there is an issue. Without `settled` the answer may name another engine, and the data would stay behind in the old one.

## Limits

Check the document first, for the same target and environment. This crate reads what is wrong as if it were not there. It does not compare what only a built app shows, such as the size of its code, and it does not count how often schedules run. A need of the type `app` and the hosts of `outbound` are addresses, so no target has to offer them.

The [specification](https://github.com/ever-co/primitives/tree/develop/spec/app-capability) has the fields of the report, the rules and the examples.
