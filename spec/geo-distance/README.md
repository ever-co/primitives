# Geographic distance

[TypeScript](../../packages/geo-distance/README.md) and [Rust](../../crates/geo-distance/README.md) implement the same spherical model. It measures the shorter great-circle arc between two positions, ignoring altitude, terrain and roads. The fixed radius is 6,371,000 metres. Millimetres express the resolution of the calculation. The spherical approximation and the quality of the input positions limit its physical accuracy.

## Input and result

A point is an object with `type` equal to `"Point"` and `coordinates` equal to exactly two finite numbers in degrees, longitude first. Longitude is between −180 and 180 inclusive. Latitude is between −90 and 90 inclusive. Both ends of the longitude interval identify the same meridian. Extra object members are ignored. Reject missing fields, other geometry types, strings in place of numbers, and positions with altitude. Transport adapters should reject duplicate JSON keys before conversion.

Use the same binary64 inputs on each host. When decoding JSON, use correctly rounded numbers. TypeScript returns a frozen copy or null from `parsePoint`. Rust validates on construction and Serde deserialization. The Rust constructor returns `GeoError::InvalidPoint` for invalid coordinates.

Round the calculated arc once to the nearest millimetre. At exactly half a millimetre the higher integer wins. Distances range from zero to 20,015,086,796 mm. A radius must be a whole number from zero through 9,007,199,254,740,991 mm. Compare the returned distance to the radius with `<=`. A radius of zero can include distinct points less than half a millimetre apart. Invalid measurement inputs raise a range error in TypeScript. Rust requires validated points and returns `GeoError::InvalidRadius` for a radius above the common limit.

## Numerical agreement

Independent platform sine and arctangent implementations can round differently near a half-millimetre boundary. Both implementations use the same order of binary64 operations without fused multiply-add or fast-math reassociation.

1. Fold the absolute longitude separation to at most 180 degrees. For crossings of the date line, add each point's gap to the nearest end of the longitude interval.
2. Let `s(d) = sin(d × π / 360)` for a nonnegative degree value up to 180. Evaluate the sine series through degree 23 by the descending odd factors in the implementations. Compute the latitude weight as the product of `s(180 − 2 × |latitude|)` for the two points.
3. For latitudes `a` and `b` and folded separation `d`, use `near = s(|a − b|)² + weight × s(d)²` and `far = s(|a + b|)² + weight × s(180 − d)²`. These complementary values preserve the small term near coincident and opposite points.
4. Take the square root of the smaller divided by the larger. Apply `x / (1 + sqrt(1 + x²))` twice, evaluate the alternating arctangent series through degree 23 and multiply by four. When `near > far`, subtract this angle from π/2. Multiply by the diameter of 12,742,000,000 mm and round once.

The rounding rule applies to the computed binary64 value. At a mathematical tie the last bits of the supplied coordinates and intermediate results can affect which integer wins. Keep the operation order when porting this code.

## Portable examples

[Point cases](vectors/points.json) exercise valid bounds, arity, foreign members and malformed data. [Distance cases](vectors/distances.json) include both poles, the date line, near-antipodal positions, a submillimetre boundary and a 50 km radius. Expected distances were calculated independently from unit vectors with 75 decimal digits of working precision. Each implementation tests both directions and the inclusive boundary.
