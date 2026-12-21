# @ever-co/number-series

Plan one operation on a numbered series. Supply the time and the full current configuration.

```ts
import { planNumberSeries } from '@ever-co/number-series';

const plan = planNumberSeries({
  action: 'allocate',
  at: '2028-02-29T10:00:00.500Z',
  policy: 'MONTHLY',
  nextValue: 27,
  lastResetAt: null,
  active: true,
  prefix: 'R-',
  padding: 4,
  step: 1,
});
// plan.issued is { value: 27, formatted: 'R-0027' }.
// Store 28 and the first instant of February together.
```

Use `action: 'advance'` with a positive `target` to skip ahead, or `action: 'reset'` for a due restart. Check the original row under a lock or by revision. Commit the replacement with the consuming write before returning a number. See the [contract](../../spec/number-series/README.md) for period rules, bounds and errors.
