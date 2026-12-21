# API report

## dist/index.d.cts

```ts
export interface RetryPlan {
  readonly maxAttempts: number;
  readonly delaysMs: readonly number[];
}
export interface RetryJitter {
  readonly fraction: number;
  readonly sample: number;
}
/** Return a delay after a failed attempt, or null once the attempt budget is spent. */
export declare function retryDelayMs(plan: RetryPlan, attempt: number, jitter?: RetryJitter): number | null;
```

## dist/index.d.ts

```ts
export interface RetryPlan {
  readonly maxAttempts: number;
  readonly delaysMs: readonly number[];
}
export interface RetryJitter {
  readonly fraction: number;
  readonly sample: number;
}
/** Return a delay after a failed attempt, or null once the attempt budget is spent. */
export declare function retryDelayMs(plan: RetryPlan, attempt: number, jitter?: RetryJitter): number | null;
```
