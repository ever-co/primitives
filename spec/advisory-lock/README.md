# Advisory locks in one shared database

A co-installed Gauzy, Teams and Demand deployment shares one PostgreSQL database. Two products that derive different numbers for the same resource do not contend at all, so the guard is one agreed derivation, one agreed key space and a registry that says who may use which domain.

## Names

1. A domain is 1 to 32 bytes of lowercase letters, digits or `_`, starting with a letter. Rejection is `LOCK_DOMAIN_INVALID`.
2. A member is 1 to 512 UTF-8 bytes with no control character and no leading or trailing whitespace. Rejection is `LOCK_MEMBER_INVALID`. A member may contain the separator `:`; a domain never can.
3. The hashed name is `<domain>:<member>`, joined by exactly one separator. Because a domain never contains the separator, the first one always ends the domain and the pair is recoverable from the name.

## Registry

`registry.json` is the only place a seed and a key space are stated. A product supplies neither at runtime.

1. `version` must be 1 or the result is `LOCK_REGISTRY_VERSION_UNSUPPORTED`.
2. `seed` must be 16 lowercase hex digits and non-zero, else `LOCK_REGISTRY_SEED_INVALID`. PostgreSQL skips its seed mixing for zero, so zero is the unseeded hash and not a database-scoped key space.
3. Product names follow the domain rules. A repeated product is `LOCK_REGISTRY_PRODUCT_DUPLICATE`.
4. Each product declares an inclusive `pairRange` of 32-bit `key1` values: non-empty, inside `i32`, never containing 0, else `LOCK_REGISTRY_RANGE_INVALID`. A range that shares a number with an earlier product is `LOCK_REGISTRY_RANGE_OVERLAP`.
5. A domain is `bigint` or `pair`. A `pair` domain states a `key1` inside its own product's range, else `LOCK_REGISTRY_KEY_OUTSIDE_RANGE`. A domain listed under two products is `LOCK_REGISTRY_DOMAIN_DUPLICATE`. A domain outside the registry is `LOCK_REGISTRY_DOMAIN_UNKNOWN`.
6. Refusals arrive in this order: version, seed, product, range, then each domain against the ranges and against every earlier domain. `tools/advisory-lock-registry.mjs` applies the same rules to the file in CI.

## Derivation

`hashtextextended(name, seed)` is PostgreSQL's published function and is what both runtimes implement: Jenkins lookup3 over the UTF-8 bytes, the seed folded in as an extra 12-byte chunk when it is non-zero, the 64-bit result read as a signed `bigint`. A key is therefore provable with `SELECT hashtextextended('<domain>:<member>', <seed>);`, and `sql_for` and `sqlFor` print that statement.

The pair form is a second resource, not a spelling of the first: PostgreSQL keeps the two key spaces apart. A legacy `pg_advisory_lock(key1, key2)` caller keeps its call only through the registered mapping — `key1` is the number the registry allocated to the domain, `key2` is the low 32 bits of the same derivation. Asking for a domain in the space it was not registered in is `LOCK_KEY_SPACE_MISMATCH`. A key derived from an `ever-idempotency` request fingerprint uses its first eight bytes directly; that is `derive_fingerprint_key`, and it must be registered like any other key.

## Collision rule

1. A resource is `(space, key)`. Two resources in different spaces never conflict.
2. Inside one space the key is the whole identity, so a registration that lands on a live key is refused as `LOCK_KEY_COLLISION`, naming both `(domain, member)` pairs, and `owner_of` answers who holds a number.
3. A domain keeps one key space from its first registered member; moving a live lock into the other space is `LOCK_KEY_SPACE_MISMATCH`.
4. One domain holds at most 1,000,000 members, which keeps its birthday collision probability near 5.4 × 10⁻⁸. Beyond it is `LOCK_MEMBER_LIMIT`.

## Fences

A fence is a positive integer through 9007199254740991, the same bound `spec/concurrency/README.md` publishes. Zero or above the bound is `LOCK_FENCE_INVALID`; the next fence past the bound is `LOCK_FENCE_EXHAUSTED`. A fence only moves when a lease is granted, so an old holder can be told, from the current row alone, that its token is stale.

## Vectors

`vectors/keys.json` is generated, never edited: `node tools/advisory-lock-vectors.mjs --write` runs `cargo run --package ever-advisory-lock --example keys`, and CI compares the committed file with the same output. It holds 44 bigint keys, 16 pair keys, 10 name refusals and 2 registry refusals for the 15 registered domains of `registry.json`, four members each. The Rust crate replays it in `crates/advisory-lock/tests/vectors.rs` against a separate transliteration of the published C, and `@ever-co/advisory-lock` replays the same file in Jest. `registry.json` is the input to that generation and to `tools/advisory-lock-registry.mjs`.

Codes: `LOCK_DOMAIN_INVALID`, `LOCK_MEMBER_INVALID`, `LOCK_MEMBER_LIMIT`, `LOCK_FINGERPRINT_INVALID`, `LOCK_KEY_SPACE_MISMATCH`, `LOCK_KEY_COLLISION`, `LOCK_FENCE_INVALID`, `LOCK_FENCE_EXHAUSTED`, `LOCK_REGISTRY_VERSION_UNSUPPORTED`, `LOCK_REGISTRY_SEED_INVALID`, `LOCK_REGISTRY_PRODUCT_DUPLICATE`, `LOCK_REGISTRY_DOMAIN_DUPLICATE`, `LOCK_REGISTRY_RANGE_INVALID`, `LOCK_REGISTRY_RANGE_OVERLAP`, `LOCK_REGISTRY_KEY_OUTSIDE_RANGE`, `LOCK_REGISTRY_DOMAIN_UNKNOWN`.
