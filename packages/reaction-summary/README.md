# @ever-co/reaction-summary

Group a scoped read of reactions for display. Keep the original rows in the host so it can resolve names and the viewer's own reaction ID after grouping.

```ts
import { summarizeReactions } from '@ever-co/reaction-summary';

const rows = [
  { recordId: 'note', emoji: '👏', actorId: 'kai', occurredAtMs: 30 },
  { recordId: 'note', emoji: '👏', actorId: 'lin', occurredAtMs: 10 },
  { recordId: 'note', emoji: '👏', actorId: 'kai', occurredAtMs: 20 },
];

const groups = summarizeReactions(rows, ['note'], 'kai');
// [{ recordId: 'note', emoji: '👏', rowIndexes: [1, 2], viewerIndex: 2 }]
```

The count is `rowIndexes.length`. Both kinds of index refer to the original input. Use `viewerIndex !== null` to detect the viewer, including a match at index zero.

Pass records of one kind in one scope. The caller determines visibility and resolves actor IDs, times and missing profile data. Pass `null` for an unknown time. The [contract](../../spec/reaction-summary/README.md) defines ordering and error handling.
