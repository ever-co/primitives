# @ever-co/return-receipts

Plan one delivery against the complete set of lines in a return. Quantities are decimal strings.

```ts
import { planReturnReceipt } from '@ever-co/return-receipts';

const plan = planReturnReceipt({
  lines: [
    { id: 'a', requested: '3', received: '1', damaged: '0' },
    { id: 'b', requested: '2', received: '0', damaged: '0' },
  ],
  deliveries: [{ id: 'a', received: '1.5', damaged: '0.5' }],
});
// Only a changes. plan.accounted is '3.000000' and plan.outstanding is '2.000000'.
```

Pass one entry per delivered line, including an explicit zero for an absent count. The host checks scope, identity and version, applies each delivery once and decides what can be restocked. See the [contract](../../spec/return-receipts/README.md) for storage limits and error codes.
