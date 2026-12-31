# ever-pick-list

Check assignment, start, completion and cancellation of a warehouse pick list.

```rust
use ever_pick_list::{PickLineStatus, PickListDecision, PickListRefusal, PickListRequest,
    PickListStatus, decide_pick_list};

let result = decide_pick_list(&PickListRequest::Cancel {
    status: PickListStatus::Assigned,
    lines: Some(vec![PickLineStatus::Pending, PickLineStatus::Canceled]),
});
assert_eq!(result, PickListDecision::Refused(PickListRefusal::PickListHasPicks { count: 1 }));
```

Pass `None` for unread lines and supply the states if the decision requests them. Use `count_pick_list_lines` to refresh counts from new data. The caller handles permissions, concurrency, updates and events. See the [transition and counting rules](../../spec/pick-list/README.md).
