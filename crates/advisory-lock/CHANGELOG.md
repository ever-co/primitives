# Changelog

## 0.1.0

Initial release. Derive the advisory-lock key of a resource from `<domain>:<member>` and one published seed, read the
key-space registry that says which product may use which domain, and keep the `bigint` space apart from the legacy
`(key1, key2)` pair space. A key is provable against the database with `SELECT hashtextextended('<domain>:<member>',
<seed>)`, and `sql_for` prints that statement. A domain nobody registered is `LOCK_REGISTRY_DOMAIN_UNKNOWN`, a pair
range handed to two products is `LOCK_REGISTRY_RANGE_OVERLAP`, a registration landing on a live key is
`LOCK_KEY_COLLISION`, a domain asked for in the space it was not registered in is `LOCK_KEY_SPACE_MISMATCH`, and a name
that blurs `<domain>:<member>` is `LOCK_DOMAIN_INVALID` or `LOCK_MEMBER_INVALID`.
