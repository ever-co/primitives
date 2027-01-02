# API report

## dist/index.d.cts

```ts
declare const waves: readonly ["DRAFT", "RELEASED", "IN_PROGRESS", "PICKED", "PARTIALLY_PICKED", "CLOSED", "CANCELED"];
declare const lists: readonly ["PENDING", "ASSIGNED", "IN_PROGRESS", "PICKED", "CANCELED"];
declare const lines: readonly ["PENDING", "PICKED", "SHORT", "SKIPPED", "CANCELED"];
export type PickWaveStatus = typeof waves[number];
export type PickListStatus = typeof lists[number];
export type PickLineStatus = typeof lines[number];
/** Omit unread arrays. Include one fact per row, including canceled rows, from a single scoped snapshot. */
export type PickWaveRequest = {
  readonly status: PickWaveStatus;
} & ({
  readonly action: 'release';
  readonly binned?: readonly boolean[];
} | {
  readonly action: 'start' | 'closeShort';
} | {
  readonly action: 'complete';
  readonly lists?: readonly PickListStatus[];
  readonly lines?: readonly PickLineStatus[];
} | {
  readonly action: 'close';
  readonly lists?: readonly PickListStatus[];
} | {
  readonly action: 'cancel';
  readonly lines?: readonly PickLineStatus[];
});
export type PickWaveDecision = {
  readonly need: 'binned' | 'lists' | 'lines';
} | {
  readonly next: Exclude<PickWaveStatus, 'DRAFT'>;
} | {
  readonly reason: 'WAVE_ILLEGAL_TRANSITION' | 'WAVE_NO_LIST';
} | {
  readonly reason: 'PICK_LINE_UNBINNED' | 'PICK_LIST_OPEN' | 'PICK_LIST_HAS_PICKS';
  readonly count: number;
};
/** Request missing facts or decide one move. The caller checks the revision and owns every write. */
export declare function decidePickWave(input: PickWaveRequest): PickWaveDecision;
export {};
```

## dist/index.d.ts

```ts
declare const waves: readonly ["DRAFT", "RELEASED", "IN_PROGRESS", "PICKED", "PARTIALLY_PICKED", "CLOSED", "CANCELED"];
declare const lists: readonly ["PENDING", "ASSIGNED", "IN_PROGRESS", "PICKED", "CANCELED"];
declare const lines: readonly ["PENDING", "PICKED", "SHORT", "SKIPPED", "CANCELED"];
export type PickWaveStatus = typeof waves[number];
export type PickListStatus = typeof lists[number];
export type PickLineStatus = typeof lines[number];
/** Omit unread arrays. Include one fact per row, including canceled rows, from a single scoped snapshot. */
export type PickWaveRequest = {
  readonly status: PickWaveStatus;
} & ({
  readonly action: 'release';
  readonly binned?: readonly boolean[];
} | {
  readonly action: 'start' | 'closeShort';
} | {
  readonly action: 'complete';
  readonly lists?: readonly PickListStatus[];
  readonly lines?: readonly PickLineStatus[];
} | {
  readonly action: 'close';
  readonly lists?: readonly PickListStatus[];
} | {
  readonly action: 'cancel';
  readonly lines?: readonly PickLineStatus[];
});
export type PickWaveDecision = {
  readonly need: 'binned' | 'lists' | 'lines';
} | {
  readonly next: Exclude<PickWaveStatus, 'DRAFT'>;
} | {
  readonly reason: 'WAVE_ILLEGAL_TRANSITION' | 'WAVE_NO_LIST';
} | {
  readonly reason: 'PICK_LINE_UNBINNED' | 'PICK_LIST_OPEN' | 'PICK_LIST_HAS_PICKS';
  readonly count: number;
};
/** Request missing facts or decide one move. The caller checks the revision and owns every write. */
export declare function decidePickWave(input: PickWaveRequest): PickWaveDecision;
export {};
```
