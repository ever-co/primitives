# @ever-co/outbox-heads

Select the first unfinished event of each partition when it is due. A waiting event blocks its partition, even if a successor is ready. Pass the observation time explicitly and use the returned positions on the same ordered snapshot.

```ts
import { selectOutboxHeads } from '@ever-co/outbox-heads';

const rows = [
  { partition: 'order:8', availableAtMs: 5000 },
  { partition: 'order:8', availableAtMs: null },
  { partition: 'order:9', availableAtMs: 1000 },
];
selectOutboxHeads(rows, 2, 1000); // [2]
selectOutboxHeads(rows, 2, 5000); // [0, 2]
```

Include the oldest unfinished event in each partition. Resolve scope and partition keys before selection. Null availability means the Unix epoch. Persist claims while holding the same transaction locks. The selector has no storage, clock or publishing side effects. See the [contract](../../spec/outbox-heads/README.md).
