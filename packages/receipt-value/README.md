# @ever-co/receipt-value

Use the original value and the quantity already received to calculate the next receipt's share.

```ts
import { receiptValue } from '@ever-co/receipt-value';

const source = { value: '1.00', decimals: 2, quantity: '3' };
receiptValue({ ...source, receivedBefore: '0', received: '1' }); // '0.33'
receiptValue({ ...source, receivedBefore: '1', received: '1' }); // '0.34'
receiptValue({ ...source, receivedBefore: '2', received: '1' }); // '0.33'
```

Quantities and amounts are unsigned decimal strings. Pass the original posted value on each call. The result always has the requested scale. Read the prior count from the same source revision you update and record each receipt once. The [contract](../../spec/receipt-value/README.md) defines the limits and error codes.
