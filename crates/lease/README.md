# ever-lease

Hold one background job for one worker, with a fencing token the holder can prove is still valid before it writes.

```rust
use ever_advisory_lock::{Fence, LockKey};
use ever_lease::{HolderId, HolderProof, Lease};

let key = LockKey::from_big_int(-7_000_000_000);
let holder = HolderId::new("worker-01")?;
let row = Lease::new(key, holder.clone(), Fence::new(7)?, 1_700_000_000_060)?;
let proof = HolderProof { record: &row, token: Fence::new(7)?, holder: &holder, now_ms: 1_700_000_000_000 }.evaluate();
assert!(proof.is_valid());
let replay = HolderProof { record: &row, token: Fence::new(6)?, holder: &holder, now_ms: 1_700_000_000_000 }.evaluate();
assert_eq!(replay.code(), "LEASE_SUPERSEDED");
# Ok::<(), Box<dyn std::error::Error>>(())
```

Read the [published contract](../../spec/lease/README.md) first: a proof is checked fence, then holder, then term, so a displaced worker's replay is refused as `LEASE_SUPERSEDED` naming the current holder and fence. A grant always raises the fence by one, even for the same holder, and a renewal never moves it. Terms run from `MIN_LEASE_MS` to `MAX_LEASE_MS`; work that may outlive its term uses `hold_lease`, which renews and stops the moment the proof fails. `occurrence_key` takes the key from the published `spec/advisory-lock/registry.json`, so a job nobody registered is `LEASE_JOB_UNREGISTERED`. The crate owns no table, no driver and no lock statement: `LeaseHost` and `LeaseSession` are implemented by the product, which holds the advisory lock and the lease row. Handle refusals by `LeaseError::code` and `LeaseProof::code`.
