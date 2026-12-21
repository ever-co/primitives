# API report

## dist/index.d.cts

```ts
export interface ReturnCounts {
  readonly id: string;
  readonly received: string;
  readonly damaged: string;
}
export interface ReturnLine extends ReturnCounts {
  readonly requested: string;
}
export interface ReturnReceiptInput {
  readonly lines: readonly ReturnLine[];
  readonly deliveries: readonly ReturnCounts[];
}
export interface ReceiptUpdate extends ReturnCounts {
  readonly outstanding: string;
}
export interface ReturnReceiptPlan {
  readonly updates: readonly ReceiptUpdate[];
  readonly accounted: string;
  readonly outstanding: string;
}
/** Plan one delivery. Totals include lines omitted from the delivery. */
export declare function planReturnReceipt(input: ReturnReceiptInput): ReturnReceiptPlan;
```

## dist/index.d.ts

```ts
export interface ReturnCounts {
  readonly id: string;
  readonly received: string;
  readonly damaged: string;
}
export interface ReturnLine extends ReturnCounts {
  readonly requested: string;
}
export interface ReturnReceiptInput {
  readonly lines: readonly ReturnLine[];
  readonly deliveries: readonly ReturnCounts[];
}
export interface ReceiptUpdate extends ReturnCounts {
  readonly outstanding: string;
}
export interface ReturnReceiptPlan {
  readonly updates: readonly ReceiptUpdate[];
  readonly accounted: string;
  readonly outstanding: string;
}
/** Plan one delivery. Totals include lines omitted from the delivery. */
export declare function planReturnReceipt(input: ReturnReceiptInput): ReturnReceiptPlan;
```
