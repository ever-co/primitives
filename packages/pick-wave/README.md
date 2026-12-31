# @ever-co/pick-wave

Decide whether a group of warehouse pick lists can advance or must wait for more work.

```ts
import { decidePickWave } from '@ever-co/pick-wave';

const result = decidePickWave({
  action: 'complete',
  status: 'IN_PROGRESS',
  lists: ['PICKED', 'CANCELED'],
  lines: ['PICKED', 'SHORT', 'CANCELED'],
});
// { next: 'PARTIALLY_PICKED' }
```

Start with just the action and status to avoid unnecessary reads. When the result contains `need`, supply the named array from the same snapshot and call again. An empty array records a known empty set. Refusals identify the reason and, where applicable, the number of blocking rows. The caller handles conflicts, writes and list withdrawals. See the [transition rules](../../spec/pick-wave/README.md).
