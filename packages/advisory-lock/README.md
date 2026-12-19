# @ever-co/advisory-lock

Derive the same advisory-lock key the Rust kit derives, from the same published key-space registry.

```js
const { deriveKey, loadRegistry, sqlFor } = require('@ever-co/advisory-lock');

const registry = loadRegistry(process.env.REGISTRY_JSON);
const key = deriveKey('gauzy_timesheet_import', 'worker-01', registry);
console.log(sqlFor('gauzy_timesheet_import', 'worker-01', registry), key.toString());
```

`spec/advisory-lock/README.md` is the contract, `spec/advisory-lock/registry.json` is the Git-owned
allocation (one database seed, each product's domains and pair ranges) and
`spec/advisory-lock/vectors/keys.json` is generated from it, so the NestJS side and the Rust side
replay the same values instead of each inventing its own. Keys are `bigint`, because an advisory key
spans the whole signed 64-bit range and a JavaScript `number` does not. A domain nobody registered
throws `AdvisoryLockError` with code `LOCK_REGISTRY_DOMAIN_UNKNOWN`, a range handed to two products
throws `LOCK_REGISTRY_RANGE_OVERLAP`, and a name that blurs `<domain>:<member>` throws
`LOCK_DOMAIN_INVALID` or `LOCK_MEMBER_INVALID`. This package holds no connection and issues no SQL:
it returns the number and the statement that proves it.
