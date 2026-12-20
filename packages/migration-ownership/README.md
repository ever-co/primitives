# Migration ownership

Build one ledger from the table lists declared for a release. Validate the planned migrations in memory before passing the ordered, missing entries to a storage adapter.

```ts
import { Ledger } from '@ever-co/migration-ownership';

const ledger = new Ledger([{ product: 'store', tables: ['stock_item'] }]);
ledger.mapConcept('stock', 'store');
ledger.register({
  product: 'store', order: 2, tables: ['stock_item'], budget: 50,
  kind: 'create-table', checksum: 'a'.repeat(64),
});
const pending = ledger.missing([]);
```

The example uses a fixture checksum. The host supplies checksums of the actual migrations, obtains the release lock, applies the pending entries and enforces each row budget. The ledger has no database access.

See the [shared contract](../../spec/migration-ownership/README.md) for ordering, naming and refusal rules.
