# API report

## dist/index.d.cts

```ts
export interface PartialReceipt {
  /** Posted value for the entire quantity, in major units. */
  readonly value: string;
  /** Number of fractional places in one posting, from 0 to 6. */
  readonly decimals: number;
  readonly quantity: string;
  /** Total quantity accepted before this receipt. */
  readonly receivedBefore: string;
  /** Quantity accepted on this receipt alone. */
  readonly received: string;
}
/** Return this receipt's share in major units with exactly the requested decimal places. */
export declare function receiptValue(input: PartialReceipt): string;
```

## dist/index.d.ts

```ts
export interface PartialReceipt {
  /** Posted value for the entire quantity, in major units. */
  readonly value: string;
  /** Number of fractional places in one posting, from 0 to 6. */
  readonly decimals: number;
  readonly quantity: string;
  /** Total quantity accepted before this receipt. */
  readonly receivedBefore: string;
  /** Quantity accepted on this receipt alone. */
  readonly received: string;
}
/** Return this receipt's share in major units with exactly the requested decimal places. */
export declare function receiptValue(input: PartialReceipt): string;
```
