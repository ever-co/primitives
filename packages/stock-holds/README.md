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

Apply the signed quantity change only after authorization. Keep the returned text exact when recording a movement.

```ts
import { adjustReservedStock } from '@ever-co/stock-holds';

const held = adjustReservedStock('0.1', '0.2'); // '0.300000'
adjustReservedStock(held, '-0.2'); // '0.100000'
```

The adjustment checks the aggregate range even for unlimited supply. The host verifies the individual hold, prevents duplicate releases and writes the movement and balance together.
