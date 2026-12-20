# Travel time

[TypeScript](../../packages/travel-estimate/README.md) and [Rust](../../crates/travel-estimate/README.md) calculate a duration from a measured distance and an explicit travel policy. The caller chooses the policy and decides when measurements are available. No routing, clocks or global defaults are involved.

| Input | Unit | Inclusive range |
|---|---|---|
| Distance | millimetres | 0 to 9,007,199,254,740,991 |
| Speed | metres per hour | 1 to 4,294,967,295 |
| Route multiplier | thousandths | 1 to 4,294,967,295 |
| Minimum and maximum | seconds | 0 to 4,294,967,295 each |

Require integers and an ordered pair of bounds. A multiplier of 1000 uses the input distance unchanged. A multiplier of 1300 adds 30 percent. All fields are required. TypeScript rejects inherited fields and raises `RangeError` on invalid input. Rust uses unsigned types and checks the distance limit before validating the policy.

Compute the numerator as `distanceMm × detourPermille × 3600`. Divide by `speedMetersPerHour × 1000000`. The two factors of 1000 convert millimetres to metres and thousandths to a ratio. Take the ceiling of this exact fraction once. Clamp to the inclusive interval from minimum to maximum. Zero distance returns the minimum. Equal bounds give the same result for every valid distance.

The numerator is below 2⁹⁷. The Rust calculation uses 128-bit unsigned integers and TypeScript uses BigInt. Converting to the result type after clamping preserves a one-millimetre difference even when an intermediate product exceeds the safe integer range.

[Shared cases](vectors/estimates.json) give the expected seconds or `null` for an invalid input. They include exact seconds and adjacent distances, both bounds, the largest fields and examples where binary floating-point loses the final fraction.
