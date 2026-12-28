# @ever-co/json-list-budget

Find the largest prefix or suffix that fits in a compact JSON array. Keep the encoded items in the caller and pass their UTF-8 sizes to the calculation.

```ts
import { fitJsonList } from '@ever-co/json-list-budget';

const items = ['10', 'true', '"ok"'];
const encoder = new TextEncoder();
const sizes = items.map((item) => encoder.encode(item).byteLength);
const range = fitJsonList(sizes, 11, 'tail');
const body = range ? '[' + items.slice(range.start, range.end).join(',') + ']' : null;
// body is '[true,"ok"]' and range.bytes is 11.
```

Pass a null budget for an unbounded list. The default retains the head. An empty input or a budget too small for one item returns null. Measure complete, already encoded values. Include quotes and escapes in each size and leave the brackets and commas to the helper.

See the [contract](../../spec/json-list-budget/README.md) for range and error cases.
