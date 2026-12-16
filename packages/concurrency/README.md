# @ever-co/concurrency

Check client revision requirements and select a predicate for a conditional write. The package does no I/O beyond the reader the host supplies.

```ts
import { parseIfMatch, resolveExpectedVersion, bumpVersion } from '@ever-co/concurrency';

const header = parseIfMatch('"3", "5"');
if (header?.status === 'match') {
  const expected = await resolveExpectedVersion(header.expectation, async () => 5);
  if (expected !== null) {
    const next = bumpVersion(expected);
    // Update only the intended row at revision 5, setting its revision to 6.
  }
}
```

Check `bumpVersion` before the write. It raises `VERSION_EXHAUSTED` at the safe integer limit. A missing or legacy nonpositive version starts at 1. `formatEntityTag` rejects invalid values with `VERSION_INVALID`. Use `evaluateVersionedWrite` to interpret the affected count. A read check alone cannot prevent an intervening edit.

The numeric tag compatibility policy accepts legacy weak tags and unquoted numbers. Hosts that require strict HTTP semantics should enforce their transport rules first. Pass plain resolver data. Objects and arrays cannot supply a revision by coercion.

[Shared cases and behavior](https://github.com/ever-co/primitives/tree/develop/spec/concurrency)
