# @ever-co/job-attempts

Plan the end of one job attempt or reclaim it after a timeout. The caller provides a snapshot and timestamps in milliseconds.

```ts
import { planJobAttemptEnd } from '@ever-co/job-attempts';

const plan = planJobAttemptEnd(
  { status: 'RUNNING', attemptCount: 2, startedAtMs: 1000 },
  { kind: 'reclaim', observedAtMs: 61001, windowMs: 60000 },
);
// plan.changes describes cancellation after 60001 ms.
```

A reclaim returns null at the exact deadline, before it, or when the start time is unknown. A finish can supply an outcome, a later attempt count and a measured duration. An invalid state raises `JOB_EXECUTION_STATE_INVALID`. An invalid time or unsafe duration raises `JOB_EXECUTION_TIME_INVALID`.

Use the row's identity, scope and every field of `plan.expected` in one conditional update. Only one affected row confirms the change. Check the target column range before writing. A completed plan says nothing about delivery of external work.
