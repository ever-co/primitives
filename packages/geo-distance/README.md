# @ever-co/geo-distance

Validate two-dimensional GeoJSON points and compare the shortest spherical arc to a radius. All distances and radii use whole millimetres. Longitude comes first.

```ts
import { parsePoint, distanceMillimeters, withinRadius } from '@ever-co/geo-distance';

const west = parsePoint({ type: 'Point', coordinates: [179.999, 0] });
const east = parsePoint({ type: 'Point', coordinates: [-179.999, 0] });
if (west && east) {
  distanceMillimeters(west, east);     // 222390
  withinRadius(west, east, 222_390);   // true
  withinRadius(west, east, 222_389);   // false
}
```

`parsePoint` copies the geometry into a frozen point or returns `null`. Foreign members are ignored. Both measurement functions validate their arguments and throw `RangeError` on invalid input. A radius must be a nonnegative safe integer.

The model uses a 6,371 km sphere. Use a separate routing service for travel distance and apply any access or coverage policy in the caller. The [shared contract](../../spec/geo-distance/README.md) defines rounding and the portable test cases.
