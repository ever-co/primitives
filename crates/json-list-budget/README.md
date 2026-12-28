# ever-json-list-budget

Choose the largest prefix or suffix of a compact JSON array within a byte ceiling. Supply the UTF-8 byte lengths of complete encoded elements, including quotes and escapes. The helper adds brackets and commas and keeps the original order.

```rust
use ever_json_list_budget::{fit_json_list, JsonListRange, Keep};

let kept = fit_json_list(&[2, 4, 4], Some(11), Keep::Tail)?;
assert_eq!(kept, Some(JsonListRange { start: 1, end: 3, bytes: 11 }));
# Ok::<(), ever_json_list_budget::ListError>(())
```

A missing budget requests the full array. An empty list or a first element too large to fit produces no selection. Sizes are positive and budgets are nonnegative. Values and complete results must fit the shared safe integer range through 9,007,199,254,740,991.
