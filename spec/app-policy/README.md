# The policy document of a gateway

A gateway stands in front of web apps and decides who may open them. It decides alone, from one signed document that the platform writes for it. The document is written for one gateway, has a number that only goes up, and replaces the one before as a whole.

[One document](vectors/example.json) has every field. The rows of the other files change it: `set` gives values and `remove` names fields, by their JSON Pointer.

## Fields

A field that is marked with `?` may be left out, but it is never `null`. A field that is not listed here refuses the document.

| Field | Value |
| --- | --- |
| `protocol` | 1 |
| `gateway` | Id of the gateway that the document is for |
| `version` | A whole number from 1. It only goes up |
| `localSeen?` | `number` and `id` of the last change made at the gateway that the document has taken in |
| `issuedAt` | A time |
| `staleAfter`, `refuseAfter` | Durations after `issuedAt` |
| `workspace`, `owner` | Ids of those whom the document is from |
| `apps[]` | See below |
| `people[]` | `id` (`per_…`), `status`, and `groups`: ids of groups and the built-in groups `admins` and `members`. Only the status `active` gives rights |
| `groups[]` | `id` (`grp_…`), `name`, and `claim?`: name of the group where people sign in |
| `signIn?` | See below |
| `limits?` | A block of the program that uses it |

| Field of an app | Value |
| --- | --- |
| `id` (`app_…`), `environment`, `host` | An app stands once for each environment, and a host stands once |
| `route` | Exactly one of `binding` (a capital letter, then up to 63 more, digits or `_`), `inner` (a host, as in `host`), `service` (`http://<name>.<namespace>:<port>`) and `port` (1 to 65535). The two names of a service have up to 63 small letters, digits and `-`, the last one is not a number, and the port has no zero in front. So each route has one spelling |
| `access.default` | `invited`, `members`, `signed-in` or `public` |
| `access.publicRoutes[]` | `path`, `methods?`, `tokenOnly?`, as [the rules for requests](../app-route/README.md) read them |
| `access.roles` | Names of the roles that the app has beside `user` and `admin` |
| `access.foreignOrigins?`, `access.frameable?` | Origins in their normal form |
| `access.resourcePolicy?` | `same-origin` or `cross-origin` |
| `access.cors?` | `gateway` or `app` |
| `access.adminsMayOpen?` | Without `false` it is true |
| `signIn?` | `mode`: `identity`, `headers`, `oidc` or `own`, and `headers?` with the header names `user?`, `email?`, `name?`, `roles?` |
| `grants[]` | `subject`, `role`, `mailDomain?` (only with a `source:`), `until?` |
| `closedPaths?`, `checkPaths?` | Paths that nobody calls from outside, and paths that show whether the app works |
| `state?` | `ready`, `deploying`, `needsSetup`, `paused`, `off` or `removed` |
| `mode?`, `until?` | `readOnly`, and a time when that ends |
| `services?` | A block of the program that uses it |

| Field of `signIn` | Value | Without it |
| --- | --- | --- |
| `lifetimes.home?` | How long a session of the gateway's own pages lasts without use, up to 90 days | 30 days |
| `lifetimes.app?` | How long a session of an app lasts without use, up to 30 days | 7 days |
| `lifetimes.admin?` | After how long an administrator signs in again, up to 1 day | 24 hours |
| `lifetimes.fresh?` | How old a sign-in may be for a dangerous action, up to 1 hour | 10 minutes |
| `secondFactor?` | Who needs a second proof: `off`, `admins` or `everyone` | `admins` |
| `failClosed?` | Whether nobody gets in any more when the document is `expired` | `false` |

The ways in which people sign in are never in the document. They are changed at the gateway itself, so nobody who can sign a document can add one.

An id or a name that a program gives has 1 to 128 ASCII letters, digits, `.`, `_`, `:` and `-`. After `app_`, `per_` and `grp_` it has 1 to 64 letters, digits, `_` and `-`. A name for people has 1 to 256 characters, and so has a subject. A host is in the normal form of the rules for requests. A path starts with a slash.

A time is written like `2026-12-01T12:00:00Z`, perhaps with three digits for milliseconds. A duration has days, hours, minutes and seconds with up to five digits each, like `PT24H` or `P1DT12H`. A lifetime has only one unit, which is not seconds: `P7D`, `PT24H` or `PT10M`. It is at least 5 minutes, and for `fresh` 1 minute.

`limits` and `services` may be empty. `services` may also have an empty `ai`, `connections` and `tools`. For anything else in them the caller says whether it knows every field. Nothing is asked about a block that is empty.

## Checks

[Documents](vectors/documents.json) give the first problem: its reason and its place.

1. A `protocol` above 1 is `protocol`. Nothing else is looked at, because a newer document may have anything.
2. A field that is not known is `field_unknown`. It comes before every other problem, because it explains the rest. Of several such fields the first one counts: fields in the order of the tables above, required ones first, and in one block the known fields before the unknown ones. Unknown names are ordered by their UTF-16 code units.
3. Every other problem is `form`, in the same order. The last one is an entry that stands twice.

A subject of another kind, a role that the app does not have and a group that is not in the list are no problems. They give nobody a right. If they refused the document, a removal in it would not take effect either.

## Head, parts and signature

[Signed documents](vectors/signed.json) are written as sorted JSON, the form that [packages](../app-package/README.md) use. The bytes are cut into at most 64 parts of at most 1 MiB. A writer fills every part but the last one, and a cut may fall inside a letter. The head is sorted JSON too:

| Field | Value |
| --- | --- |
| `protocol` | 1 |
| `kind` | `policy`. It keeps the signature from standing for anything else that the key signs |
| `gateway`, `version` | As in the document |
| `parts` | The SHA-256 of each part in their order, as `sha256:` and 64 small hexadecimal digits |
| `size` | Bytes of all parts together |
| `next?` | `key`, the public JWK that signs the next documents, and `owner?`, the new owner |

The signature is over the bytes of the head. A head with `next` has a second signature over the same bytes, from the new key. It proves that somebody holds that key. From the moment when such a document is in force, only the new key counts.

A reader refuses in this order:

1. `signature`: the pinned key did not sign the head.
2. `form`, `protocol`, `field_unknown`: the head itself, with the order of the checks above. A key with a secret part (`d` or `k`) or without `kty` is `form`.
3. `gateway`: the head is for another gateway.
4. `signature`: there is `next`, but no signature of its key.
5. `version`: the number is not higher than the highest one that this gateway has seen.
6. For each part in its order: `part_missing`, `hash`, and `form` if it is larger than 1 MiB.
7. `form`: the parts together have another size, or they are no sorted JSON.
8. The problems of the document, with their place. Then `form` at `/gateway` or `/version` if the head says something else.
9. `workspace`, then `owner`. If `next` names an owner, the document is from that one, otherwise from the known one.

Up to the fifth step no part is needed. In the examples `signed` names the keys that signed. A key's signature is the SHA-256 of its `x` and the bytes of the head, so that the examples need no real signatures. `parts` of a row replaces shared parts, and `null` takes one away.

A writer refuses a document with a problem, and `owner` at `/owner` if `next` names another owner than the document.

## Putting a document in force

[Documents that follow each other](vectors/take.json) give the document in force, what it opens (`opens`) and what would wait. In each row the document and the one in force (`inForce`) are the example with changes, and the apps of `former` are those of the example with changes. `held` is the difference that is left out of the new document while everything waits. Without `hold` the new document counts as it is. With it, and with a yes to every entry, the result is the same.

First the changes made at the gateway are laid over the document. The rows of `local` show them.

1. `localSeen` names the last change that the document has taken in. If no change has this number and this id, the document has taken in none of them, and that is reported. Without `localSeen` it has taken in none either.
2. A person whom a change took is in the document with the status `removed` and without groups, after all others if the document does not name this person. An app that a change took has the state `off`, unless it is `removed`.
3. If the document has taken in the last change that took a person or an app, and the person is `active` or the app is not `paused`, `off` or `removed`, the document gives it back. That waits, with or without `hold`, and a yes in `accepted` does not count for it. The change itself has to lose what it takes.

Then the result is compared with the document in force. Without one nothing is wider than before.

| Kind | What opens | While it waits |
| --- | --- | --- |
| `new_admin` | An active person is in `admins` and was not | The person is not in `admins` |
| `group_claim` | A group has a `claim` that it did not have. `value` is the new one | The group has no claim |
| `longer_lifetime` | A lifetime of `signIn` is longer, with every default | The old one |
| `weaker_second_factor`, `fails_open` | Fewer people need a second factor, or an expired document still lets people in | The old value |
| `route_shared` | An app has the route of another one. `value` has the `id` and the `environment` of that one | The app is `off`. Its route and host are the new ones |
| `wider_default` | The default lets in more people: `invited`, `members`, `signed-in`, `public` | The old one |
| `public_route`, `token_route` | Nothing of a route was public, or not in this way. `token_route` is one with `tokenOnly` | What both documents open, in the old way |
| `more_methods` | Some methods of a route were public. `methods` has the others | The methods that were public |
| `foreign_origin`, `frame_origin` | An origin is new in `foreignOrigins` or `frameable` | It is not there |
| `cross_origin`, `app_cors` | `resourcePolicy` is `cross-origin` or `cors` is `app`, and was not | The old value |
| `app_grant` | A grant to another app | What both grants give |
| `admin_grant` | A grant with the role `admin` to anybody but an app | What both grants give |
| `source_grant` | Another grant to everyone of one way to sign in | What both grants give |
| `members_grant` | A grant to `members` in an app whose default was `invited`, whatever its role | What both grants give |
| `admins_may_open` | `adminsMayOpen` was `false` and is not any more | `false` |
| `check_path` | A new check path | It is not there |
| `opened_path` | A path of `closedPaths` is not there any more, and [the rules for requests](../app-route/README.md) do not find it closed or refused either | It stays closed, after the others |

The entries follow the document: first people, then groups, then `signIn`, then each app in the order of the table. An entry that stands twice in the document is named once.

A grant is old if one grant in force with the same subject gives at least as much: the same role or `admin`, no mail domain or the same one, and an end that is not earlier. Every role gives at least `user`. Two grants both give the role that they share, or the other one if one of them is `admin`, and otherwise `user`. They give the one mail domain, or nothing if there are two, and the earlier end. For `members_grant` the role does not count, only the end. Other grants to people, groups, agents and services are the usual way to let somebody in, so they are never named.

A route is open already as far as routes of the same kind cover its path. Such a route has the same path, or it ends with `/*` and the path starts with the rest. `HEAD` is open where `GET` is. A path that is never public opens nothing. If several old routes say in which way a path stays open, the exact one counts first and then the longest. Of what stays open, a route that another one covers is left out, unless the new document has it itself.

An app is compared with the one in force with the same `id` and `environment`. If it is not there or `removed`, the last entry in `former` counts. Without one the app is new, and is compared with an app for `members` that has nothing else. Its check paths are named, but they do not wait (`canWait` is false). Nothing is said about an app that is `removed` now.

A route is shared if an app that is neither `off` nor `removed` has it, and so does another entry of `apps`, with another `id` or another `environment`: in the new document, in `former`, or in the one in force unless it is `removed` there. If there are several such entries, the first in the order of `id` and `environment` is named. Nothing is said if the app itself was in force with this route and was neither `off` nor `removed`. So an app that waits still waits in the next document, and one that somebody said yes to does not ask again. Two routes are the same if they have the same kind and the same text.

In the answer `former` has the apps in force that the new document does not have any more, or only with the state `removed` or with another route.

## Rights

[Rights](vectors/rights.json) depend on the app, the caller and the time. All grants that fit add up. If a row has `sameAs`, that caller gets the same answer.

1. Somebody who did not sign in (`nobody`) may open only an app with the default `public`, and has no role there, also not `user`. A person whose status is not `active` gets the same answer. A person who is not in `people` may still have signed in, and has no group except a stated one.
2. A grant with `until` counts before that time, not at it.
3. A grant to `per_…` is for that person, a grant to `grp_…`, `admins` or `members` for the people with that group. A person has the groups in `people`, and each group of the document whose `claim` is, letter for letter, one of the names that the source of this session stated (`statedGroups`). So `admins` and `members` never come from a source. A grant to `source:<id>` is for everyone who signed in that way this time. With `mailDomain` it also needs a verified address with exactly one `@` and exactly this domain, without regard to the case of ASCII letters.
4. An agent has the grants to its own `agt_…`, a service those to its `svc_…`. Nothing else is for them, also not the default of the app, so they need a grant in a public app too.
5. `default` lets in everyone who signed in with `signed-in` and `public`, and the group `members` with `members`.
6. A person in `admins` has the role `admin`. `viaAdmins` is true if no grant gives that role. With `adminsMayOpen: false` neither the group nor a grant to `admins` counts, so an admin has the rights of everybody else.
7. Everybody else who has a grant or is let in has `user`. Then follow `admin` and the roles of the app in its order, if a grant gives them.

An app may call another one if it has a grant to `app:<id>` and both are in the same environment. A host without an app has no answer.

An app with `mode: readOnly` takes only reading requests, until the time in `until`. A document is `stale` from `staleAfter` and `expired` from `refuseAfter` on. A clock that is behind `issuedAt` makes it no older.

`signIn` gives the rules for signing in, with every default and the times in milliseconds.
