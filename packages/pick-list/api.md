# API report

## dist/index.d.cts

```ts
import { PickLineStatus, PickLineStatus as PickLineStatus$1, PickListStatus, PickListStatus as PickListStatus$1 } from "@ever-co/pick-wave";
export interface PickListCounts {
  readonly lineCount: number;
  readonly pickedCount: number;
  readonly shortCount: number;
  readonly pendingCount: number;
}
/** Omit an unread line set. Supply an empty array only for a known empty list. */
export type PickListRequest = {
  readonly status: PickListStatus$1;
} & ({
  readonly action: 'assign';
  readonly hasPicker: boolean;
} | {
  readonly action: 'start';
} | {
  readonly action: 'complete' | 'cancel';
  readonly lines?: readonly PickLineStatus$1[];
});
export type PickListDecision = {
  readonly need: 'lines';
} | {
  readonly next: 'ASSIGNED' | 'IN_PROGRESS' | 'CANCELED';
} | {
  readonly next: 'PICKED';
  readonly counts: PickListCounts;
} | {
  readonly reason: 'PICK_LIST_ILLEGAL_TRANSITION' | 'PICK_LIST_NO_PICKER';
} | {
  readonly reason: 'PICK_LINE_PENDING' | 'PICK_LIST_HAS_PICKS';
  readonly count: number;
};
/** A short pick contributes to both the picked and short counters. */
export declare function countPickListLines(lines: readonly PickLineStatus$1[]): PickListCounts;
/** Decide one list move. The host owns picker checks, parent updates and events. */
export declare function decidePickList(input: PickListRequest): PickListDecision;
export type { PickLineStatus, PickListStatus };
```

## dist/index.d.ts

```ts
import { PickLineStatus, PickLineStatus as PickLineStatus$1, PickListStatus, PickListStatus as PickListStatus$1 } from "@ever-co/pick-wave";
export interface PickListCounts {
  readonly lineCount: number;
  readonly pickedCount: number;
  readonly shortCount: number;
  readonly pendingCount: number;
}
/** Omit an unread line set. Supply an empty array only for a known empty list. */
export type PickListRequest = {
  readonly status: PickListStatus$1;
} & ({
  readonly action: 'assign';
  readonly hasPicker: boolean;
} | {
  readonly action: 'start';
} | {
  readonly action: 'complete' | 'cancel';
  readonly lines?: readonly PickLineStatus$1[];
});
export type PickListDecision = {
  readonly need: 'lines';
} | {
  readonly next: 'ASSIGNED' | 'IN_PROGRESS' | 'CANCELED';
} | {
  readonly next: 'PICKED';
  readonly counts: PickListCounts;
} | {
  readonly reason: 'PICK_LIST_ILLEGAL_TRANSITION' | 'PICK_LIST_NO_PICKER';
} | {
  readonly reason: 'PICK_LINE_PENDING' | 'PICK_LIST_HAS_PICKS';
  readonly count: number;
};
/** A short pick contributes to both the picked and short counters. */
export declare function countPickListLines(lines: readonly PickLineStatus$1[]): PickListCounts;
/** Decide one list move. The host owns picker checks, parent updates and events. */
export declare function decidePickList(input: PickListRequest): PickListDecision;
export type { PickLineStatus, PickListStatus };
```
