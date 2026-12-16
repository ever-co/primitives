# @ever-co/money

Represent amounts with decimal strings. Round explicitly at a stated boundary, then convert to integer minor units or database storage.

```ts
import { Money } from '@ever-co/money';

const total = Money.of('10.00', 'USD');
const shares = total.allocate([1, 1, 1]);
console.log(shares.map(share => share.toMinorUnits())); // [334n, 333n, 333n]
```

The currency precision and strategy registries are application settings. Configure them once at startup. Never mutate the default registry per request or per tenant. Use an explicit precision when working with instruments whose precision differs between installations. Inspect a thrown domain error's `code` instead of matching its message.
