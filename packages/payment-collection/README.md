# @ever-co/payment-collection

Use this package to check cumulative limits and derive payment collection status in one currency.
Read the counters together. Apply the returned fields in one conditional write, then retry from a
fresh snapshot on conflict. A late session hint can return `null`, which means no write.

```ts
import { planPaymentCollectionChange } from '@ever-co/payment-collection';

const patch = planPaymentCollectionChange(
  {
    currency: 'USD',
    amount: '12',
    authorizedAmount: '12',
    capturedAmount: '10',
    refundedAmount: '0',
    canceledAmount: '0',
    status: 'PARTIALLY_CAPTURED',
  },
  { kind: 'CANCEL', amount: '2.00' },
);
// { canceledAmount: '2', status: 'COMPLETED' }
```

Check the underlying payment and provider permissions separately before applying a movement.
The aggregate capture ceiling is the collection amount. The caller also owns currency matching,
idempotency, timestamps and the storage precision decision.

See the [shared contract](../../spec/payment-collection/README.md) for all limits and error codes.
