# ever-app-policy

Let a gateway decide alone who may open which web app. The platform writes one document for each gateway and signs it. The gateway checks it, keeps it, and then needs nobody for an answer. The crate reads, checks and writes this document, says what it opens, and looks up rights in it. It has no I/O, no clock and no source of random numbers, and it never panics on what it reads. The TypeScript package `@ever-co/app-policy` gives the same answer.

```rust
use ever_app_policy::{PolicyCaller, PolicyExpected, SignedHead, read_policy, write_policy};
use serde_json::{Map, Value, json};

# fn verify(_: &Map<String, Value>, signature: &[u8], _: &[u8]) -> bool { signature == b"right" }
# let pinned_key = Map::new();
let document = json!({
    "protocol": 1, "gateway": "gtw_home", "version": 412,
    "issuedAt": "2026-12-01T12:00:00Z", "staleAfter": "PT24H", "refuseAfter": "P30D",
    "workspace": "wks_north", "owner": "cp_main",
    "apps": [{
        "id": "app_notes", "environment": "production", "host": "notes.example.com",
        "route": { "service": "http://notes:8080" },
        "access": { "default": "members", "publicRoutes": [], "roles": ["editor"] },
        "grants": [{ "subject": "grp_editors", "role": "editor" }],
    }],
    "people": [{ "id": "per_ada", "status": "active", "groups": ["grp_editors"] }],
    "groups": [{ "id": "grp_editors", "name": "Editors" }],
});
let written = write_policy(&serde_json::from_value(document)?, None, None)?;

let signed = SignedHead { head: &written.head, signature: b"right", next_signature: None };
let expected = PolicyExpected {
    gateway: "gtw_home", workspace: "wks_north", owner: "cp_main",
    key: &pinned_key, // the public JWK from the installation
    newer_than: 411,  // the highest version that this gateway has ever seen
};
let part_of = |digest: &str| {
    let part = written.parts.iter().find(|part| part.digest == digest);
    part.map(|part| &part.bytes)
};
let policy = read_policy(signed, part_of, expected, verify, None)?.policy;

let app = policy.app_at("notes.example.com").ok_or("no app")?;
let ada = PolicyCaller::Person { id: "per_ada", source: None, verified_mail: None, stated_groups: &[] };
let right = policy.right_of(app, ada, 1_796_212_800_000).ok_or("no right")?;
assert_eq!(right.roles, ["user", "editor"]);
# Ok::<(), Box<dyn std::error::Error>>(())
```

`verify` is your function for the signature. It gets a public JWK, the signature and the signed bytes, and says `true` only if they fit. `read_policy_head` reads the head alone, to learn which parts to fetch.

## Taking a document

A document is taken as a whole or not at all. When it is refused, keep the one that is in force and report the `reason`:

| Reason | What is wrong |
| --- | --- |
| `signature` | It is not signed by the pinned key, or not also by the new one |
| `gateway`, `workspace`, `owner` | It is for another gateway, or from somebody else. One key can sign for many gateways, so a right signature is not enough |
| `version` | A document with this number or a higher one was there before |
| `protocol`, `field_unknown` | It is written for a newer gateway. The new field may be one that closes something, so it is not ignored |
| `part_missing`, `hash` | A part is missing, or it has other bytes than the head says |
| `form` | Anything else. `path` names the field |

Store the highest version before you use the document. To read a stored document again, give the `expected` from the time when you took it.

If the head has `next`, it names the key for the documents after this one, and the new owner if that changes too. Such a head has two signatures, the second one in `next_signature`. Pin `next.key` when the document is in force. From then on the old key counts for nothing.

The fields of `limits` and of the `services` of an app belong to the program that uses them. Give a function `knows` that says whether you know everything in such a block. Without it a block that is not empty refuses the document.

The types implement `serde`, so a program can keep a document in its own form. Deserializing alone does not check it: take a document from `read_policy`, or from `check_policy` if you trust where it comes from.

## Putting a document in force

`take_policy` compares a document that you read with the one that is in force:

```rust
use ever_app_policy::{LocalChange, Policy, Taken, TakeOptions, WideningKind, take_policy};
# use ever_app_policy::PolicyDocument;
# use serde_json::json;
# let in_force: PolicyDocument = serde_json::from_value(json!({
#     "protocol": 1, "gateway": "gtw_home", "version": 412,
#     "issuedAt": "2026-12-01T12:00:00Z", "staleAfter": "PT24H", "refuseAfter": "P30D",
#     "workspace": "wks_north", "owner": "cp_main", "groups": [], "apps": [],
#     "people": [{ "id": "per_ada", "status": "active", "groups": ["members"] }, { "id": "per_ben", "status": "active", "groups": [] }],
# }))?;
# let mut received = in_force.clone();
# received.people[0].groups.push("admins".to_owned());

// Somebody removed Ben at the gateway, and the new document makes Ada an administrator.
let takes = Some(Taken::Person { person: "per_ben".to_owned() });
let options = TakeOptions {
    in_force: Some(&in_force), // `document` of the last call
    former: &[],               // every entry that earlier calls gave as `former`
    changes: &[LocalChange { number: 1, id: "lch_4f1c".to_owned(), takes }],
    hold: true,                // what opens more waits for a yes
    accepted: &[],             // entries of `waiting` that somebody said yes to
};
let taken = take_policy(&received, &options);
assert_eq!(taken.waiting[0].kind, WideningKind::NewAdmin);
assert_eq!(taken.document.people[1].status, "removed");
let policy = Policy::new(taken.document);
# Ok::<(), Box<dyn std::error::Error>>(())
```

- `opened` is what the document opens now and `waiting` what it would open. Show both to the administrators. An entry has the kind, the place and the new value, so a yes counts for exactly what somebody saw. Keep the document as you received it and call `take_policy` again after a yes.
- What waits keeps only what the old and the new document both give, except that a group keeps its old claim. The rest of the document counts at once. So a removal never waits because something else does.
- A new app has nothing to compare with. It starts with the default `members`, and everything that opens it further can wait. Its check paths do not wait (`can_wait` is false), because the first release is tried through them.
- The answer has in `former` the apps that are gone or have another route now, as they were. Keep them for a while, such as 30 days, and give all of them as `former` in later calls, the latest at the end. An app that comes back is then not new. Otherwise two documents, one without the app and one with it, could open what one document cannot.
- An app with the route of another app, or of the same app in another environment, would show what that one shows, with its own access. That waits too (`RouteShared`), and the app is `off` until then. It also counts if the other app left the route, except for a `port`, which is free again.
- Give every change that an administrator made at the gateway in `changes`, with a number that goes up and a random id. A removed person stays removed and a closed app stays off. If the document has taken the change in and still gives the person or the app back, that waits (`PersonBack`, `AppBack`), also without `hold`. After a yes keep the change, but without `takes`.
- `local_changes_unknown` says that the document names a change that this gateway did not make, for example because its store came back from a copy. Then every change counts. Report it.

## Rights

`right_of` adds up all grants that fit at this time: to the person, a group, all `members`, all `admins`, everyone of one way to sign in (`source:<id>`, perhaps with a mail domain), an agent or a service. Give it the `source` of this session and only an address that the source states as verified.

- Who signed in and may open the app has the role `user`. `None` means no right at all. A grant with a role that the app does not have gives `user` and nothing more.
- A person in the group `admins` has the role `admin` in every app. `via_admins` says that it came from there and not from a grant. Write that down. If the app says `adminsMayOpen: false`, an admin has the rights of everybody else, and a grant to `admins` does not count.
- Somebody who did not sign in is `PolicyCaller::Nobody`. Only a public app lets such a visitor in, with no role, also not `user`. Tell the app no person then.
- A person whose status is not `active` gets the same answer as somebody who did not sign in. End the sessions of this person.
- A person also has each group whose `claim` is one of the names in `stated_groups`, letter for letter. Give there what the source of this session stated, and only if you trust that source for groups: somebody who runs another source could use the same name. `admins` and `members` never come from a source.
- The state of an app does not change rights. Look at `app.state` and `is_read_only` yourself.

`peer` says whether another app may call this one, and fits the rules of `ever-app-route`. A grant to an app counts in the same environment only, so a preview cannot call the app that people use. `age` says whether the document is fresh, stale or expired. `sign_in` gives the lifetimes of sessions in milliseconds, who needs a second factor, and whether an expired document lets nobody in any more, each with its default.

## Writing a document

`write_policy` gives the bytes of the head, which you sign, and the parts by their digest. It refuses what a gateway would refuse. Raise `version` with every document, also after a new key.

The [specification](https://github.com/ever-co/primitives/tree/develop/spec/app-policy) has all fields, the order of the checks and the examples.
