# @ever-co/app-policy

Let a gateway decide alone who may open which web app. The platform writes one document for each gateway and signs it. The gateway checks it, keeps it, and then needs nobody for an answer. The package reads, checks and writes this document, says what it opens, and looks up rights in it. It has no I/O, and the Rust crate `ever-app-policy` gives the same answer.

```ts
import { readPolicy, readPolicyHead } from '@ever-co/app-policy';

const expected = {
  gateway: 'gtw_home', workspace: 'wks_north', owner: 'cp_main',
  key: pinnedKey, // the public JWK from the installation
  newerThan: 411, // the highest version that this gateway has ever seen
};
const signed = { head, signature };
const first = await readPolicyHead(signed, expected, verify);
if (first.ok) {
  const parts = await fetchParts(first.head.parts); // a Map from digest to bytes
  const read = await readPolicy(signed, digest => parts.get(digest), expected, verify);
  if (read.ok) {
    const { policy } = read;
    const app = policy.appAt('notes.example.com');
    const right = app && policy.rightOf(app, { kind: 'person', id: 'per_ada' }, Date.now());
    right?.roles; // ['user', 'admin']
  } else {
    read.reason; // for example 'field_unknown'
  }
}
```

`verify` is your function for the signature. It gets a public JWK, the signature and the signed bytes, and says `true` only if they fit. An error counts as no.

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

If the head has `next`, it names the key for the documents after this one, and the new owner if that changes too. Such a head has two signatures, the second one in `nextSignature`. Pin `next.key` when the document is in force. From then on the old key counts for nothing.

The fields of `limits` and of the `services` of an app belong to the program that uses them. Give a function `knows` that says whether you know everything in such a block. Without it a block that is not empty refuses the document.

## Putting a document in force

`takePolicy` compares a document that you read with the one that is in force:

```ts
import { Policy, takePolicy } from '@ever-co/app-policy';

const taken = takePolicy(received, {
  inForce, // `document` of the last call
  former, // every entry that earlier calls gave as `former`
  changes, // every change that somebody made at this gateway
  hold: true, // what opens more waits for a yes
  accepted, // entries of `waiting` that somebody said yes to
});
const policy = new Policy(taken.document);
```

- `opened` is what the document opens now and `waiting` what it would open. Show both to the administrators. An entry has the kind, the place and the new value, so a yes counts for exactly what somebody saw. Keep the document as you received it and call `takePolicy` again after a yes.
- What waits keeps only what the old and the new document both give, except that a group keeps its old claim. The rest of the document counts at once. So a removal never waits because something else does.
- A new app has nothing to compare with. It starts with the default `members`, and everything that opens it further can wait. Its check paths do not wait (`canWait: false`), because the first release is tried through them.
- The answer has in `former` the apps that are gone or have another route now, as they were. Keep them for a while, such as 30 days, and give all of them as `former` in later calls, the latest at the end. An app that comes back is then not new. Otherwise two documents, one without the app and one with it, could open what one document cannot.
- An app with the route of another app, or of the same app in another environment, would show what that one shows, with its own access. That waits too (`route_shared`), and the app is `off` until then. It also counts if the other app left the route, except for a `port`, which is free again.
- Give every change that an administrator made at the gateway in `changes`, with a number that goes up and a random id. A removed person stays removed and a closed app stays off. If the document has taken the change in and still gives the person or the app back, that waits (`person_back`, `app_back`), also without `hold`. After a yes keep the change, but without `takes`.
- `localChangesUnknown` says that the document names a change that this gateway did not make, for example because its store came back from a copy. Then every change counts. Report it.

## Rights

`rightOf` adds up all grants that fit at this time: to the person, a group, all `members`, all `admins`, everyone of one way to sign in (`source:<id>`, perhaps with a mail domain), an agent or a service. Give it the `source` of this session and only an address that the source states as verified.

- Who signed in and may open the app has the role `user`. Undefined means no right at all. A grant with a role that the app does not have gives `user` and nothing more.
- A person in the group `admins` has the role `admin` in every app. `viaAdmins` says that it came from there and not from a grant. Write that down. If the app says `adminsMayOpen: false`, an admin has the rights of everybody else, and a grant to `admins` does not count.
- Somebody who did not sign in is `{ kind: 'nobody' }`. Only a public app lets such a visitor in, with no role, also not `user`. Tell the app no person then.
- A person whose status is not `active` gets the same answer as somebody who did not sign in. End the sessions of this person.
- A person also has each group whose `claim` is one of the names in `statedGroups`, letter for letter. Give there what the source of this session stated, and only if you trust that source for groups: somebody who runs another source could use the same name. `admins` and `members` never come from a source.
- The state of an app does not change rights. Look at `app.state` and `isReadOnly` yourself.

`peer` says whether another app may call this one, and fits the rules of `@ever-co/app-route`. A grant to an app counts in the same environment only, so a preview cannot call the app that people use. `age` says whether the document is `fresh`, `stale` or `expired`. `policy.signIn` has the lifetimes of sessions in milliseconds, who needs a second factor, and whether an expired document lets nobody in any more, each with its default.

## Writing a document

`writePolicy` gives the bytes of the head, which you sign, and the parts by their digest. It refuses what a gateway would refuse. Raise `version` with every document, also after a new key.

The [specification](https://github.com/ever-co/primitives/tree/develop/spec/app-policy) has all fields, the order of the checks and the examples.
