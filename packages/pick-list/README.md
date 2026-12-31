# @ever-co/pick-list

Check assignment, start, completion and cancellation of a warehouse pick list.

```ts
import { decidePickList } from '@ever-co/pick-list';

const result = decidePickList({
  status: 'IN_PROGRESS',
  action: 'complete',
  lines: ['PICKED', 'SHORT', 'SKIPPED'],
});
// { next: 'PICKED', counts: { lineCount: 3, pickedCount: 2, shortCount: 2, pendingCount: 0 } }
```

Omit unread lines to check the list state first. A result of `{ need: 'lines' }` asks for the line states from the same snapshot. Use `countPickListLines` to refresh counts from new data. The caller handles permissions, concurrency, updates and events. See the [transition and counting rules](../../spec/pick-list/README.md).
