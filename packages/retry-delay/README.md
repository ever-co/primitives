# @ever-co/retry-delay

Calculate the wait after a failed attempt. The caller supplies the schedule and any jitter sample. A returned zero means retry immediately. A returned `null` means the attempt budget is spent.

```ts
import { retryDelayMs } from '@ever-co/retry-delay';

const plan = { maxAttempts: 4, delaysMs: [1000, 5000] };
retryDelayMs(plan, 1); // 1000
retryDelayMs(plan, 2, { fraction: 0.2, sample: 0.75 }); // 5500
retryDelayMs(plan, 3); // 5000
retryDelayMs(plan, 4); // null
```

Count the original attempt as one. Check retry eligibility before calling. The host owns the clock and queue. See the [contract](../../spec/retry-delay/README.md) for validation, jitter and errors.
