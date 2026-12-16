# ever-ids

Construct and check canonical ULIDs and UUIDv4 identifiers using the same [specification and examples](https://github.com/ever-co/primitives/tree/develop/spec/ids) as `@ever-co/ids`. The library performs no I/O and has no runtime dependencies.

```rust
use ever_ids::{is_sortable_id, is_uuid_v4, sortable_id, uuid_v4};

let event = sortable_id(1, &[0; 10], "evt")?;
assert_eq!(event, "evt_00000000010000000000000000");
assert!(is_sortable_id(&event, "evt"));
let id = uuid_v4(&[0; 16])?;
assert!(is_uuid_v4(&id));
# Ok::<(), ever_ids::IdError>(())
```

The example uses zeros for repeatability. Supply fresh cryptographically secure random bytes for every real identifier. Use an empty prefix for bare ULIDs. Otherwise supply up to 32 lowercase ASCII letters or digits, starting with a letter. Times are unsigned 48-bit Unix milliseconds. Keys with the same prefix sort by time, with arbitrary order within a millisecond.

`IdError::code` exposes the same stable construction errors as the TypeScript implementation.
