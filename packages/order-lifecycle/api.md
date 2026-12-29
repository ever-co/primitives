# API report

## dist/index.d.cts

```ts
declare const states: readonly ["DRAFT", "PENDING", "REQUIRES_ACTION", "CONFIRMED", "PROCESSING", "COMPLETED", "CANCELED", "ARCHIVED"];
declare const actors: readonly ["STAFF", "SYSTEM", "CUSTOMER", "PROVIDER"];
declare const payments: readonly ["NOT_PAID", "AWAITING", "AUTHORIZED", "PARTIALLY_AUTHORIZED", "PARTIALLY_CAPTURED", "CAPTURED", "PARTIALLY_REFUNDED", "REFUNDED", "CANCELED", "FAILED"];
declare const shipments: readonly ["NOT_FULFILLED", "PARTIALLY_FULFILLED", "FULFILLED", "PARTIALLY_RETURNED", "RETURNED", "CANCELED"];
export type OrderStatus = typeof states[number];
export type OrderActor = typeof actors[number];
export type OrderPaymentStatus = typeof payments[number];
export type OrderFulfillmentStatus = typeof shipments[number];
/** The host supplies trusted facts from the same revision of the order. */
export interface OrderTransitionContext {
  readonly actor: OrderActor;
  readonly paymentStatus: OrderPaymentStatus;
  readonly fulfillmentStatus: OrderFulfillmentStatus;
  readonly hasCapture: boolean;
  readonly hasShipped: boolean;
  readonly isSettled: boolean;
  readonly hasOpenApproval: boolean;
}
export interface OrderTransition {
  readonly status: OrderStatus;
  readonly timestampField?: 'placedAt' | 'completedAt' | 'canceledAt';
}
/** List structural successors in display order. A move still has to pass its guards. */
export declare function orderSuccessors(from: OrderStatus): readonly OrderStatus[];
/** Return false for a denied move. Reject incomplete or unknown facts. */
export declare function canTransitionOrder(from: OrderStatus, to: OrderStatus, context: OrderTransitionContext): boolean;
/** Select the field to stamp. The host owns the clock, revision check and write. */
export declare function planOrderTransition(from: OrderStatus, to: OrderStatus, context: OrderTransitionContext): OrderTransition;
/** Exact payment totals and attempts from one order revision. */
export interface OrderPaymentFacts {
  readonly orderStatus: OrderStatus;
  readonly grandTotal: string;
  readonly creditTotal: string;
  readonly authorized: string;
  readonly voided: string;
  readonly captured: string;
  readonly refunded: string;
  readonly hasRequiresMoreSession: boolean;
  readonly hasPendingSession: boolean;
  readonly hasFailedAttempt: boolean;
}
/** Cumulative line quantities in a common unit from the same revision. */
export interface OrderFulfillmentFacts {
  readonly orderStatus: OrderStatus;
  readonly orderedQuantity: string;
  readonly writtenOffQuantity: string;
  readonly dismissedQuantity: string;
  readonly fulfilledQuantity: string;
  readonly receivedReturnQuantity: string;
}
/** Classify payments without rounding, choosing ledger entries or changing the order. */
export declare function deriveOrderPaymentStatus(facts: OrderPaymentFacts): OrderPaymentStatus;
/** Classify fulfillment after write-offs and dismissals. A received return takes priority. */
export declare function deriveOrderFulfillmentStatus(facts: OrderFulfillmentFacts): OrderFulfillmentStatus;
export {};
```

## dist/index.d.ts

```ts
declare const states: readonly ["DRAFT", "PENDING", "REQUIRES_ACTION", "CONFIRMED", "PROCESSING", "COMPLETED", "CANCELED", "ARCHIVED"];
declare const actors: readonly ["STAFF", "SYSTEM", "CUSTOMER", "PROVIDER"];
declare const payments: readonly ["NOT_PAID", "AWAITING", "AUTHORIZED", "PARTIALLY_AUTHORIZED", "PARTIALLY_CAPTURED", "CAPTURED", "PARTIALLY_REFUNDED", "REFUNDED", "CANCELED", "FAILED"];
declare const shipments: readonly ["NOT_FULFILLED", "PARTIALLY_FULFILLED", "FULFILLED", "PARTIALLY_RETURNED", "RETURNED", "CANCELED"];
export type OrderStatus = typeof states[number];
export type OrderActor = typeof actors[number];
export type OrderPaymentStatus = typeof payments[number];
export type OrderFulfillmentStatus = typeof shipments[number];
/** The host supplies trusted facts from the same revision of the order. */
export interface OrderTransitionContext {
  readonly actor: OrderActor;
  readonly paymentStatus: OrderPaymentStatus;
  readonly fulfillmentStatus: OrderFulfillmentStatus;
  readonly hasCapture: boolean;
  readonly hasShipped: boolean;
  readonly isSettled: boolean;
  readonly hasOpenApproval: boolean;
}
export interface OrderTransition {
  readonly status: OrderStatus;
  readonly timestampField?: 'placedAt' | 'completedAt' | 'canceledAt';
}
/** List structural successors in display order. A move still has to pass its guards. */
export declare function orderSuccessors(from: OrderStatus): readonly OrderStatus[];
/** Return false for a denied move. Reject incomplete or unknown facts. */
export declare function canTransitionOrder(from: OrderStatus, to: OrderStatus, context: OrderTransitionContext): boolean;
/** Select the field to stamp. The host owns the clock, revision check and write. */
export declare function planOrderTransition(from: OrderStatus, to: OrderStatus, context: OrderTransitionContext): OrderTransition;
/** Exact payment totals and attempts from one order revision. */
export interface OrderPaymentFacts {
  readonly orderStatus: OrderStatus;
  readonly grandTotal: string;
  readonly creditTotal: string;
  readonly authorized: string;
  readonly voided: string;
  readonly captured: string;
  readonly refunded: string;
  readonly hasRequiresMoreSession: boolean;
  readonly hasPendingSession: boolean;
  readonly hasFailedAttempt: boolean;
}
/** Cumulative line quantities in a common unit from the same revision. */
export interface OrderFulfillmentFacts {
  readonly orderStatus: OrderStatus;
  readonly orderedQuantity: string;
  readonly writtenOffQuantity: string;
  readonly dismissedQuantity: string;
  readonly fulfilledQuantity: string;
  readonly receivedReturnQuantity: string;
}
/** Classify payments without rounding, choosing ledger entries or changing the order. */
export declare function deriveOrderPaymentStatus(facts: OrderPaymentFacts): OrderPaymentStatus;
/** Classify fulfillment after write-offs and dismissals. A received return takes priority. */
export declare function deriveOrderFulfillmentStatus(facts: OrderFulfillmentFacts): OrderFulfillmentStatus;
export {};
```
