# API report

## dist/index.d.cts

```ts
declare const statuses: readonly ["NOT_PAID", "AWAITING", "FAILED", "PARTIALLY_AUTHORIZED", "AUTHORIZED", "PARTIALLY_CAPTURED", "COMPLETED", "CANCELED"];
export type PaymentCollectionStatus = (typeof statuses)[number];
/** One consistent view of the collection. All four counters are cumulative. */
export interface PaymentCollectionSnapshot {
  readonly currency: string;
  readonly amount: string;
  readonly authorizedAmount: string;
  readonly capturedAmount: string;
  readonly refundedAmount: string;
  readonly canceledAmount: string;
  readonly status: PaymentCollectionStatus;
}
export type PaymentCollectionChange = {
  readonly kind: 'AUTHORIZE' | 'CAPTURE' | 'REFUND' | 'CANCEL';
  readonly amount: string;
} | {
  readonly kind: 'AWAIT' | 'FAIL';
};
/** Apply the returned fields together only if the input snapshot is still current. */
export interface PaymentCollectionPatch {
  readonly status: PaymentCollectionStatus;
  readonly authorizedAmount?: string;
  readonly capturedAmount?: string;
  readonly refundedAmount?: string;
  readonly canceledAmount?: string;
}
/** A positive counter prevents a late session hint from replacing the amount-derived status. */
export declare function paymentCollectionHasActivity(input: PaymentCollectionSnapshot): boolean;
/** Compute the collection status from gross amounts. Refunds do not reopen captured capacity. */
export declare function derivePaymentCollectionStatus(input: PaymentCollectionSnapshot): PaymentCollectionStatus;
/** Check one aggregate movement or session hint. A null result means no write. */
export declare function planPaymentCollectionChange(input: PaymentCollectionSnapshot, change: PaymentCollectionChange): PaymentCollectionPatch | null;
export {};
```

## dist/index.d.ts

```ts
declare const statuses: readonly ["NOT_PAID", "AWAITING", "FAILED", "PARTIALLY_AUTHORIZED", "AUTHORIZED", "PARTIALLY_CAPTURED", "COMPLETED", "CANCELED"];
export type PaymentCollectionStatus = (typeof statuses)[number];
/** One consistent view of the collection. All four counters are cumulative. */
export interface PaymentCollectionSnapshot {
  readonly currency: string;
  readonly amount: string;
  readonly authorizedAmount: string;
  readonly capturedAmount: string;
  readonly refundedAmount: string;
  readonly canceledAmount: string;
  readonly status: PaymentCollectionStatus;
}
export type PaymentCollectionChange = {
  readonly kind: 'AUTHORIZE' | 'CAPTURE' | 'REFUND' | 'CANCEL';
  readonly amount: string;
} | {
  readonly kind: 'AWAIT' | 'FAIL';
};
/** Apply the returned fields together only if the input snapshot is still current. */
export interface PaymentCollectionPatch {
  readonly status: PaymentCollectionStatus;
  readonly authorizedAmount?: string;
  readonly capturedAmount?: string;
  readonly refundedAmount?: string;
  readonly canceledAmount?: string;
}
/** A positive counter prevents a late session hint from replacing the amount-derived status. */
export declare function paymentCollectionHasActivity(input: PaymentCollectionSnapshot): boolean;
/** Compute the collection status from gross amounts. Refunds do not reopen captured capacity. */
export declare function derivePaymentCollectionStatus(input: PaymentCollectionSnapshot): PaymentCollectionStatus;
/** Check one aggregate movement or session hint. A null result means no write. */
export declare function planPaymentCollectionChange(input: PaymentCollectionSnapshot, change: PaymentCollectionChange): PaymentCollectionPatch | null;
export {};
```
