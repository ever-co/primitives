# API report

## dist/index.d.cts

```ts
export interface OutboxCandidate {
  readonly partition: string;
  readonly availableAtMs: number | null;
}
/** Select input positions of due partition heads from an ordered snapshot of unfinished events. */
export declare function selectOutboxHeads(candidates: readonly OutboxCandidate[], limit: number, nowMs: number): readonly number[];
```

## dist/index.d.ts

```ts
export interface OutboxCandidate {
  readonly partition: string;
  readonly availableAtMs: number | null;
}
/** Select input positions of due partition heads from an ordered snapshot of unfinished events. */
export declare function selectOutboxHeads(candidates: readonly OutboxCandidate[], limit: number, nowMs: number): readonly number[];
```
