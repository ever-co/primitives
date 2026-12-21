# @ever-co/bulk

Inspect a decoded bulk request before invoking handlers. The plan discloses positions, operation names and issue fields while the payload stays with the caller.

```ts
import { planBulk } from '@ever-co/bulk';

const plan = planBulk(
  { items: [{ op: 'create', sku: 'A' }, { op: 'delete' }] },
  { cap: 100, required: { create: ['sku'] } },
);
// The first item can run. The second lacks id.
// Enabling atomic execution would refuse the whole request.
```

Authorize the request before planning. Enforce transaction support and route-specific validation in the host. A preview must perform no writes. See the [contract](../../spec/bulk/README.md) for all modes and errors.
