# @ever-co/tax-basis

Compute tax on one net amount using an ordered list of resolved parts. The caller supplies the rate, currency precision and any allocation shares. Every compound part sees the rounded charges of all previous parts.

```ts
import { assessTaxParts, calculationBasisOf } from '@ever-co/tax-basis';

calculationBasisOf('FIXED', true); // 'PER_UNIT'
const result = assessTaxParts({
  currency: 'USD', decimals: 2, net: '100', quantity: '1',
  parts: [
    { amountType: 'PERCENT', rate: '0.05', isCompound: false, baseFactor: '1', factorPercent: '100' },
    { amountType: 'PERCENT', rate: '0.09975', isCompound: true, baseFactor: '1', factorPercent: '100' },
  ],
});
// result.taxAmount is '15.470000'. The second base is '105.000000'.
```

## Balancing document tax

Supply a rounded document total and exact shares in minor units. Each optional `room` limits the adjustment to that line after truncation. Check for an unassigned amount before posting.

```ts
import { balanceTaxShares } from '@ever-co/tax-basis';

const balance = balanceTaxShares('2', [
  { numerator: '9', denominator: '10', room: '0' },
  { numerator: '4', denominator: '5', room: '1' },
]);
// parts is ['0', '1']. One unit remains unassigned.
```

See the [specification](../../spec/tax-basis/README.md) for the decimal contract, rounding boundaries and error codes.
