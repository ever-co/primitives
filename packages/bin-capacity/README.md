# @ever-co/bin-capacity

Compare a signed quantity with a storage limit in another unit.

```ts
import { checkBinCapacity } from '@ever-co/bin-capacity';

const result = checkBinCapacity({
  requested: '3',
  capacity: { quantity: '1', unitDeclared: true },
  factor: '0.5',
});
if (result.status === 'EXCEEDED') {
  // result.converted is '1.500000' and result.remaining is '-0.500000'.
}
```

The caller resolves the bin and conversion factor. A missing capacity or an undeclared unit leaves the request unconverted. An excess is advisory. See the [contract](../../spec/bin-capacity/README.md) for input limits and rounding.
