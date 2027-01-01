# ever-pick-line

Decide the quantity fields to update after a pick, a replacement or a skip.

```rust
use ever_pick_line::{PickLineDecision, PickLineRequest, PickLineStatus, decide_pick_line};

let result = decide_pick_line(&PickLineRequest::Pick {
    status: PickLineStatus::Pending,
    requested: "3.000000".parse().unwrap(),
    amount: "2.500000".parse().unwrap(),
});
let PickLineDecision::Pick { next, short, .. } = result else { panic!("expected a pick") };
assert_eq!(next, PickLineStatus::Short);
assert_eq!(String::from(short), "0.500000");
```

Pass normalized amounts with six decimal places. Leave omitted quantities unchanged. The caller handles bin and stock checks, accounting and persistence. See the [outcome rules](../../spec/pick-line/README.md).
