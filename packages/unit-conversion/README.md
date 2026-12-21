# @ever-co/unit-conversion

Convert a signed quantity between units that share a reference unit. Provide the factors as exact strings and choose the target scale.

```ts
import { convertUnits } from '@ever-co/unit-conversion';

const cartons = convertUnits('7', '1', '12', 6);
// { value: '0.583333', exceedsInputWidth: false }
```

The host checks that the units belong to the same family and chooses the applicable factor for each. Rounding happens once, with ties away from zero. Check the returned width flag and the destination's range before writing a value. See the [contract](../../spec/unit-conversion/README.md) for accepted formats and error codes.
