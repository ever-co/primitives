# @ever-co/order-lifecycle

Plan one order status change using facts from an authorized snapshot.

```ts
import { planOrderTransition } from '@ever-co/order-lifecycle';

const plan = planOrderTransition('CONFIRMED', 'COMPLETED', {
  actor: 'STAFF', paymentStatus: 'CAPTURED', fulfillmentStatus: 'FULFILLED',
  hasCapture: true, hasShipped: true, isSettled: true, hasOpenApproval: false,
});
// { status: 'COMPLETED', timestampField: 'completedAt' }
```

Use `orderSuccessors` to list structural choices and `canTransitionOrder` to check a choice against the current facts. The host owns authentication, authorization, settlement, timestamps and persistence. Recheck the revision before saving. See the [transition table and refusal codes](../../spec/order-lifecycle/README.md).

Derive a status from the same authorized snapshot using `deriveOrderPaymentStatus` for amounts or `deriveOrderFulfillmentStatus` for quantities. Supply decimal strings and keep transaction selection and settlement in the host.

```ts
import { deriveOrderFulfillmentStatus } from '@ever-co/order-lifecycle';

const status = deriveOrderFulfillmentStatus({
  orderStatus: 'PROCESSING', orderedQuantity: '0.3', writtenOffQuantity: '0.1',
  dismissedQuantity: '0.2', fulfilledQuantity: '0', receivedReturnQuantity: '0',
});
// The exact remaining target is zero. The status is FULFILLED.
```
