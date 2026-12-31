# ever-pick-wave

Decide whether a group of warehouse pick lists can advance or must wait for more work.

```rust
use ever_pick_wave::{PickListStatus, PickWaveDecision, PickWaveRequest, PickWaveStatus, decide_pick_wave};

let decision = decide_pick_wave(&PickWaveRequest::Close {
    status: PickWaveStatus::Picked,
    lists: Some(vec![PickListStatus::Picked, PickListStatus::Canceled]),
});
assert_eq!(decision, PickWaveDecision::Allowed { next: PickWaveStatus::Closed });
```

Use `None` for unread facts. A `Need` response identifies the array to supply next from the same snapshot. `Some(vec![])` records a known empty set. The caller handles conflicts, writes and list withdrawals. See the [transition rules](../../spec/pick-wave/README.md).
