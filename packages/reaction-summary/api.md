# API report

## dist/index.d.cts

```ts
/** One observation in a single, already scoped read. Null time means unknown. */
export interface ReactionRow {
  readonly recordId: string;
  readonly emoji: string | null;
  readonly actorId: string | null;
  readonly occurredAtMs: number | null;
}
/** Indexes refer to the original rows. The number of selected rows is the count. */
export interface ReactionGroup {
  readonly recordId: string;
  readonly emoji: string;
  readonly rowIndexes: readonly number[];
  readonly viewerIndex: number | null;
}
/**
 * Select the earliest reaction per actor, record and emoji. Break time ties by
 * input position. Record order comes from the reader and emoji order from first use.
 */
export declare function summarizeReactions(rows: readonly ReactionRow[], recordIds: readonly string[], viewerId?: string | null): readonly ReactionGroup[];
```

## dist/index.d.ts

```ts
/** One observation in a single, already scoped read. Null time means unknown. */
export interface ReactionRow {
  readonly recordId: string;
  readonly emoji: string | null;
  readonly actorId: string | null;
  readonly occurredAtMs: number | null;
}
/** Indexes refer to the original rows. The number of selected rows is the count. */
export interface ReactionGroup {
  readonly recordId: string;
  readonly emoji: string;
  readonly rowIndexes: readonly number[];
  readonly viewerIndex: number | null;
}
/**
 * Select the earliest reaction per actor, record and emoji. Break time ties by
 * input position. Record order comes from the reader and emoji order from first use.
 */
export declare function summarizeReactions(rows: readonly ReactionRow[], recordIds: readonly string[], viewerId?: string | null): readonly ReactionGroup[];
```
