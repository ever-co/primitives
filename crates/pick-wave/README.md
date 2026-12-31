# ever-pick-wave

Decide whether a group of warehouse pick lists can advance or must wait for more work.

```rust
use ever_pick_wave::{PickListStatus, PickWaveDecision, PickWaveRequest, PickWaveStatus, decide_pick_wave};

let decision = decide_pick_wave(&PickWaveRequest::Close {
    status: PickWaveStatus::Picked,
    lists: vec![PickListStatus::Picked, PickListStatus::Canceled],
});
assert_eq!(decision, PickWaveDecision::Allowed { next: PickWaveStatus::Closed });
```

Supply facts from a consistent snapshot. The caller handles conflicts, writes and list withdrawals. See the [transition rules](../../spec/pick-wave/README.md).
