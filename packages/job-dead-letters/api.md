# API report

## dist/index.d.cts

```ts
export interface DeadLetterSnapshot {
  readonly status: 'NEW' | 'REPLAYED' | 'DISCARDED';
  /** True for any stored payload except null or an absent value. */
  readonly hasPayload: boolean;
}
export type DeadLetterDecision = {
  readonly kind: 'replay';
  readonly atMs: number;
  readonly actorId?: string;
  readonly replayedJobId?: string;
} | {
  readonly kind: 'discard';
  readonly atMs: number;
  readonly actorId?: string;
  readonly reason: string;
  /** Maximum UTF-16 code units after trimming. The caller chooses the limit. */
  readonly maxReasonUnits: number;
};
export type DeadLetterPlan = {
  readonly expected: {
    readonly status: 'NEW';
    readonly hasPayload: true;
  };
  readonly changes: {
    readonly status: 'REPLAYED';
    readonly replayedAtMs: number;
    readonly replayedByUserId?: string;
  };
  readonly metadataPatch: {
    readonly replayedJobId?: string;
  };
} | {
  readonly expected: {
    readonly status: 'NEW';
  };
  readonly changes: {
    readonly status: 'DISCARDED';
    readonly discardedAtMs: number;
    readonly discardedReason: string;
  };
  readonly metadataPatch: {
    readonly discardedByUserId?: string;
  };
};
/** Plan a conditional ledger write. The caller owns delivery, row identity and metadata merging. */
export declare function planDeadLetterDecision(snapshot: DeadLetterSnapshot, decision: DeadLetterDecision): DeadLetterPlan;
```

## dist/index.d.ts

```ts
export interface DeadLetterSnapshot {
  readonly status: 'NEW' | 'REPLAYED' | 'DISCARDED';
  /** True for any stored payload except null or an absent value. */
  readonly hasPayload: boolean;
}
export type DeadLetterDecision = {
  readonly kind: 'replay';
  readonly atMs: number;
  readonly actorId?: string;
  readonly replayedJobId?: string;
} | {
  readonly kind: 'discard';
  readonly atMs: number;
  readonly actorId?: string;
  readonly reason: string;
  /** Maximum UTF-16 code units after trimming. The caller chooses the limit. */
  readonly maxReasonUnits: number;
};
export type DeadLetterPlan = {
  readonly expected: {
    readonly status: 'NEW';
    readonly hasPayload: true;
  };
  readonly changes: {
    readonly status: 'REPLAYED';
    readonly replayedAtMs: number;
    readonly replayedByUserId?: string;
  };
  readonly metadataPatch: {
    readonly replayedJobId?: string;
  };
} | {
  readonly expected: {
    readonly status: 'NEW';
  };
  readonly changes: {
    readonly status: 'DISCARDED';
    readonly discardedAtMs: number;
    readonly discardedReason: string;
  };
  readonly metadataPatch: {
    readonly discardedByUserId?: string;
  };
};
/** Plan a conditional ledger write. The caller owns delivery, row identity and metadata merging. */
export declare function planDeadLetterDecision(snapshot: DeadLetterSnapshot, decision: DeadLetterDecision): DeadLetterPlan;
```
