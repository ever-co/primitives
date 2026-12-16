# @ever-co/ids

Use `sortableId` for timestamp-ordered keys and `uuidV4` for random identifiers. The caller supplies milliseconds and fresh cryptographically secure random bytes. The same inputs always produce the same identifier.

```ts
import { isSortableId, isUuidV4, sortableId, uuidV4 } from '@ever-co/ids';

const event = sortableId(Date.now(), crypto.getRandomValues(new Uint8Array(10)), 'evt');
const record = uuidV4(crypto.getRandomValues(new Uint8Array(16)));
isSortableId(event, 'evt'); // true
isUuidV4(record); // true
```

The optional prefix is a lowercase ASCII letter followed by up to 31 lowercase letters or digits. Omit it for a bare ULID. Compare keys only within one prefix. Multiple calls in the same millisecond can sort in either order. Use an explicit sequence for delivery order. The timestamp is visible. Keep access controls independent of identifiers.

Invalid construction throws a `DomainError` with code `ID_TIMESTAMP_INVALID`, `ID_PREFIX_INVALID` or `ID_ENTROPY_INVALID`. Predicates return false for noncanonical strings. See the [behavior and shared vectors](https://github.com/ever-co/primitives/tree/develop/spec/ids).
