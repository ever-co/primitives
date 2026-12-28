# @ever-co/job-dead-letters

Plan how a ledger records a replay or a discard. The caller provides a snapshot and a timestamp in milliseconds.

```ts
import { planDeadLetterDecision } from '@ever-co/job-dead-letters';

const plan = planDeadLetterDecision(
  { status: 'NEW', hasPayload: true },
  { kind: 'replay', atMs: 2000, actorId: 'operator-8', replayedJobId: 'retry-47' },
);
// plan.changes.status is 'REPLAYED'.
// plan.metadataPatch contains the new job ID. The failed job ID stays on the row.
```

Record replay only after the queue has acknowledged the submission. A plan neither enqueues work nor guarantees delivery. When discarding, supply a reason and a positive `maxReasonUnits` limit in UTF-16 code units. A limit that cuts through a surrogate pair raises `JOB_DEAD_LETTER_TEXT_INVALID`.

Apply the plan to the original scoped row only if the expected conditions still hold. Merge the metadata patch into the current metadata atomically. Check that exactly one row changed. If another decision won after enqueue, reconcile the submission before retrying.
