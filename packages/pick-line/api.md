# API report

## dist/index.d.cts

```ts
import { PickLineStatus } from "@ever-co/pick-wave";
/** Use normalized decimal strings with exactly six fractional digits. */
export type PickLineRequest = {
  readonly status: PickLineStatus;
  readonly requested: string;
} & ({
  readonly action: 'pick';
  readonly amount: string;
} | {
  readonly action: 'substitute';
  readonly amount: string;
  readonly hasVariant: boolean;
} | {
  readonly action: 'skip';
});
export type PickLineDecision = {
  readonly next: 'PICKED' | 'SHORT';
  readonly picked: string;
  readonly short: string;
} | {
  readonly next: 'PICKED';
  readonly substitute: string;
} | {
  readonly next: 'SKIPPED';
  readonly short: string;
} | {
  readonly reason: 'PICK_LINE_HAS_OUTCOME' | 'PICK_NEGATIVE_QUANTITY' | 'PICK_OVER_QUANTITY' | 'PICK_INVALID_SUBSTITUTION';
};
/** Return only the fields to record. The caller handles stock and any remaining obligation. */
export declare function decidePickLine(input: PickLineRequest): PickLineDecision;
export type { PickLineStatus };
```

## dist/index.d.ts

```ts
import { PickLineStatus } from "@ever-co/pick-wave";
/** Use normalized decimal strings with exactly six fractional digits. */
export type PickLineRequest = {
  readonly status: PickLineStatus;
  readonly requested: string;
} & ({
  readonly action: 'pick';
  readonly amount: string;
} | {
  readonly action: 'substitute';
  readonly amount: string;
  readonly hasVariant: boolean;
} | {
  readonly action: 'skip';
});
export type PickLineDecision = {
  readonly next: 'PICKED' | 'SHORT';
  readonly picked: string;
  readonly short: string;
} | {
  readonly next: 'PICKED';
  readonly substitute: string;
} | {
  readonly next: 'SKIPPED';
  readonly short: string;
} | {
  readonly reason: 'PICK_LINE_HAS_OUTCOME' | 'PICK_NEGATIVE_QUANTITY' | 'PICK_OVER_QUANTITY' | 'PICK_INVALID_SUBSTITUTION';
};
/** Return only the fields to record. The caller handles stock and any remaining obligation. */
export declare function decidePickLine(input: PickLineRequest): PickLineDecision;
export type { PickLineStatus };
```
