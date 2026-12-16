# Retry policy

Read the first header value. Trim surrounding whitespace, then require 8 to 255 UTF-16 code units for a supplied key. Reads ignore keys. A required write with no key requests one. An optional write with no key skips this policy.

A valid key permits an atomic claim attempt. Before work starts, the host claims the key in the authenticated scope and checks its fingerprint. Only a granted claim authorizes execution. A completed claim replays the saved status and optional body. A busy or unknown claim waits. Reuse for different input exposes at most the first eight characters of each digest. The policy does no locking.

## Fingerprints

Hash the UTF-8 JSON array of uppercased method, path without query or fragment, canonical query text and canonical body text with SHA-256. The host passes the query separately. Form decoding groups repeated names in arrival order. A singleton becomes a string. An absent query contributes an empty string. Use the parsed body unless absent, null or an empty object. Then parse nonblank raw UTF-8 as JSON when possible and keep literal text otherwise.

For GraphQL use a JSON array containing lowercased operation (default mutation), field name and canonical arguments. Remove the retry key only at the root and directly under input. Preserve keys deeper in the document.

Sort object names by UTF-16 code unit. Preserve array order. Use ECMAScript JSON number and string encoding, UTC dates and no added spaces. Omit undefined object members. Absent array elements become null. Reject nonfinite numbers and invalid dates. Limit canonical data to depth 64 and 100,000 values including the root. Reject invalid UTF-8.

## Replay

Count serialized response bytes in UTF-8, including string quotes. The default cap is 1 MiB. Keep status only if the response cannot be serialized or exceeds the cap. A missing body needs no storage. Clamp finite retention overrides to 60 through 604800 whole seconds. Store explicit UTC or offset instants so the replay timestamp is independent of host time zone.

[Portable examples](vectors/requests.json) specify decisions, exact hash preimages, resulting digests, byte limits and retention.
