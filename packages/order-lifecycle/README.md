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
