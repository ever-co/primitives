# ever-slug

Select the profile that originally produced a label. The [shared examples](https://github.com/ever-co/primitives/tree/develop/spec/slug) also run in the TypeScript package.

```rust
use ever_slug::{slugify, slug_violation, truncate_slug, SlugProfile, SlugError};

let value = slugify("Café & Crème Guide", SlugProfile::International);
assert_eq!(value, "cafe-creme-guide");
assert_eq!(slug_violation(&value, 2, 60)?, None);
assert_eq!(truncate_slug(&value, 5)?, "cafe");
# Ok::<(), SlugError>(())
```

The unicode-normalization crate supplies NFKD and Unicode mark detection. Use version 0.1.25 for Unicode 17. Version 0.1.26 uses Unicode 18 and changes 42 single-scalar results against Node 26.15.0. Upgrade the two runtimes together after running the parity check. The host chooses how to handle empty results and collisions. A short label hash does not provide uniqueness.
