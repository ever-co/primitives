# @ever-co/cart-totals

Calculate a cart or order from prices and ledger entries in one currency. Supply decimal strings for quantities and money. Resolve prices, taxes and allocations before calculating totals.

```ts
import { assertCartTotals, calculateCartTotals } from '@ever-co/cart-totals';

const totals = calculateCartTotals({
  currency: 'USD',
  currencyDecimals: 2,
  lines: [{ id: 'a', unitPrice: '19.99', quantity: '1.5', isTaxInclusive: false }],
  shippingMethods: [],
  lineAdjustments: [{ ownerId: 'a', amount: '-1' }],
  shippingAdjustments: [],
  lineTaxLines: [{ ownerId: 'a', amount: '2' }],
  shippingTaxLines: [],
  transactions: [{ type: 'CAPTURE', amount: '25' }],
});

assertCartTotals(totals);
// grandTotal is '30.990000' and outstandingTotal is '5.990000'.
```

Each line rounds half up before addition. An inclusive charge already contains its associated tax. A negative adjustment discounts its owner and a positive one adds a fee. Send the net part as netAmount when it differs from the gross. Shipping tax stays separate from taxTotal. Provide either credits or transactions to include the signed outstanding balance.

A failed reconciliation raises TOTALS_NOT_SETTLED. Invalid inputs raise TOTALS_INVALID_INPUT. Out-of-range monetary amounts raise MONEY_AMOUNT_OVERFLOW. Keep six-place results as decimal strings in storage.

[Calculation and settlement rules](https://github.com/ever-co/primitives/blob/develop/spec/cart-totals/README.md)
