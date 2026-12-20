# ever-geo-distance

Construct a point from longitude and latitude in degrees or decode a GeoJSON Point with Serde. Both paths validate coordinate bounds. Extra GeoJSON members are ignored. The distance follows the shorter arc on a sphere with a radius of 6,371 km.

```rust
use ever_geo_distance::{GeoError, Point};

let west = Point::new(179.999, 0.0)?;
let east = Point::new(-179.999, 0.0)?;
assert_eq!(west.distance_millimeters(east), 222_390);
assert!(west.within_radius(east, 222_390)?);
assert!(!west.within_radius(east, 222_389)?);
# Ok::<(), GeoError>(())
```

Use a correctly rounded binary64 JSON decoder for cross-language comparisons. For example, enable the `float_roundtrip` feature when using `serde_json`. The [shared contract](../../spec/geo-distance/README.md) defines measurement, parsing and rounding limits.
