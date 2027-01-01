# @ever-co/pick-line

Decide the quantity fields to update after a pick, a replacement or a skip.

```ts
import { decidePickLine } from '@ever-co/pick-line';

const result = decidePickLine({
  status: 'PENDING',
  requested: '3.000000',
  action: 'pick',
  amount: '2.500000',
});
// { next: 'SHORT', picked: '2.500000', short: '0.500000' }
```

Pass normalized amounts with six decimal places. Leave omitted quantities unchanged. The caller handles bin and stock checks, accounting and persistence. See the [outcome rules](../../spec/pick-line/README.md).
