# @ever-co/travel-estimate

Estimate a duration in whole seconds from a distance in millimetres. The caller supplies the speed, route multiplier and time bounds. The calculation uses integer arithmetic and rounds up once.

```ts
import { estimateTravelSeconds } from '@ever-co/travel-estimate';

const seconds = estimateTravelSeconds(750_000, {
  speedMetersPerHour: 10_000,
  detourPermille: 1300,
  minSeconds: 60,
  maxSeconds: 86_400,
});
// 750 metres × 1.3 at 10 km/h takes exactly 351 seconds.
```

All policy fields must be unsigned 32-bit integers. Speed and multiplier must be positive. The minimum may equal the maximum. Distance must be a nonnegative safe integer. Invalid arguments throw `RangeError`. Zero distance still respects the lower bound. Keep absent measurements and speed defaults in the caller.

See the [shared contract](../../spec/travel-estimate/README.md) for units and rounding.
