# API report

## dist/index.d.cts

```ts
export type AttemptOutcome = 'SUCCEEDED' | 'FAILED' | 'CANCELLED' | 'SKIPPED_OVERLAP' | 'SKIPPED_PAUSED';
export interface JobAttempt {
  readonly status: 'RUNNING' | AttemptOutcome;
  readonly attemptCount: number;
  readonly startedAtMs: number | null;
}
export type AttemptEndRequest = {
  readonly kind: 'finish';
  readonly status: AttemptOutcome;
  readonly finishedAtMs: number;
  readonly attemptCount?: number;
  readonly durationMs?: number;
} | {
  readonly kind: 'reclaim';
  readonly observedAtMs: number;
  readonly windowMs: number;
};
export interface AttemptEndPlan {
  readonly expected: JobAttempt & {
    readonly status: 'RUNNING';
  };
  readonly changes: {
    readonly status: AttemptOutcome;
    readonly finishedAtMs: number;
    readonly attemptCount: number;
    readonly durationMs: number;
  };
}
/** Plan a conditional write. A reclaim returns null while the attempt is still live or its age is unknown. */
export declare function planJobAttemptEnd(attempt: JobAttempt, request: AttemptEndRequest): AttemptEndPlan | null;
```

## dist/index.d.ts

```ts
export type AttemptOutcome = 'SUCCEEDED' | 'FAILED' | 'CANCELLED' | 'SKIPPED_OVERLAP' | 'SKIPPED_PAUSED';
export interface JobAttempt {
  readonly status: 'RUNNING' | AttemptOutcome;
  readonly attemptCount: number;
  readonly startedAtMs: number | null;
}
export type AttemptEndRequest = {
  readonly kind: 'finish';
  readonly status: AttemptOutcome;
  readonly finishedAtMs: number;
  readonly attemptCount?: number;
  readonly durationMs?: number;
} | {
  readonly kind: 'reclaim';
  readonly observedAtMs: number;
  readonly windowMs: number;
};
export interface AttemptEndPlan {
  readonly expected: JobAttempt & {
    readonly status: 'RUNNING';
  };
  readonly changes: {
    readonly status: AttemptOutcome;
    readonly finishedAtMs: number;
    readonly attemptCount: number;
    readonly durationMs: number;
  };
}
/** Plan a conditional write. A reclaim returns null while the attempt is still live or its age is unknown. */
export declare function planJobAttemptEnd(attempt: JobAttempt, request: AttemptEndRequest): AttemptEndPlan | null;
```
