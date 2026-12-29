# @ever-co/stock-holds

Check one additional hold against a stock level. Pass exact decimal strings for quantities.

```ts
import { checkStockHold } from '@ever-co/stock-holds';

const level = {
  onHand: '10', reserved: '6', safetyStock: '1',
  isUnlimited: false, allowBackorder: true, backorderLimit: '2',
};
checkStockHold(level, '5', 'preview', false); // PERMITTED
checkStockHold(level, '5', 'preview', true);  // INSUFFICIENT_AVAILABLE
```

A passing preview needs a fresh check under lock. Only the host can select the policy for negative on-hand stock. The [shared contract](../../spec/stock-holds/README.md) defines the limits and the decision order.
