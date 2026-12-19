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

Add, take away and compare the counts themselves. The arithmetic works on the same base unit count `toBaseUnits` returns, so a reversal and a difference between two levels stay exact:

```ts
import { add, allocate, compare, divideUnits, multiplyRatio, negate, subtract, sum } from '@ever-co/quantity';

compare(5000, 1250); // 1
subtract(5000, [1250, 250]); // 3500
sum([5000, 1250]); // 6250
negate(1250); // -1250, a quantity, not yet a stock movement
multiplyRatio(1250, 3, 5); // 750
divideUnits(5000, 3); // [1667, 1667, 1666], the remainder carried by the leading lots
allocate(1250, [3, 1]); // [938, 312], largest remainder first
multiplyRatio(1249, 1, 2); // throws INVALID_QUANTITY: the kit does not choose a rounding direction
```

A count outside -9,007,199,254,740,991 through 9,007,199,254,740,991 is `INVALID_QUANTITY`, and a total is refused at the step that leaves that range, not by its final total.

Use one scale and unit throughout a plan. The functions return new balances and throw a `QuantityError` on failure. Handle its stable `code` field. The initial balance is unchanged even if a later action fails.

Check the specific hold's owner, remaining quantity, expiry and revision in the host transaction. Persist the ledger, updated balance and replay record together. Keep backorders and oversubscribed balances on a policy that supports them. Read the [contract](../../spec/quantity/README.md) for range and precision limits.
