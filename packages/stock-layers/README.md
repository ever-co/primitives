# @ever-co/stock-layers

Plan a stock issue from an ordered list of open quantities. Use up to fourteen whole and six fractional digits. The caller chooses the layer order, identifies the receipts and decides how to handle any uncovered amount.

```ts
import { pickStockLayers } from '@ever-co/stock-layers';

const plan = pickStockLayers('3.01', ['1.5', '1.50']);
// plan.picks is ['1.5', '1.5'] and plan.uncovered is '0.01'.
```

See the [shared specification](../../spec/stock-layers/README.md) for validation and ordering.
