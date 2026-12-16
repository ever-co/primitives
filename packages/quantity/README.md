# @ever-co/quantity

Convert decimal text into exact base units, then compute inventory changes for one balance.

```ts
import { availableUnits, fromBaseUnits, planStockChanges, toBaseUnits } from '@ever-co/quantity';

const stock = { onHand: 5000, held: 1000, protected: 500 };
const next = planStockChanges(stock, [
  { kind: 'hold', units: toBaseUnits('2.25', 3) },
  { kind: 'consume', units: 750 }
]);
fromBaseUnits(availableUnits(next), 3); // '1.250'
```

Use one scale and unit throughout a plan. The functions return new balances and throw a `QuantityError` on failure. Handle its stable `code` field. The initial balance is unchanged even if a later action fails.

Check the specific hold's owner, remaining quantity, expiry and revision in the host transaction. Persist the ledger, updated balance and replay record together. Keep backorders and oversubscribed balances on a policy that supports them. Read the [contract](../../spec/quantity/README.md) for range and precision limits.
