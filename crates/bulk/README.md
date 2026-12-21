# ever-bulk

Validate a decoded request and get an ordered list of operations before starting writes. Keep the limits in trusted host configuration.

```rust
use ever_bulk::{Strategy, plan_bulk};
use serde_json::json;

let request = json!({"items":[{"op":"create","sku":"A"},{"op":"delete"}]});
let limits = json!({"cap":100,"required":{"create":["sku"]}});
let plan = plan_bulk(&request, &limits)?;
assert_eq!(plan.strategy, Strategy::Individual);
assert_eq!(plan.pending[0].index, 0);
assert_eq!(plan.issues[0].field.as_deref(), Some("id"));
# Ok::<(), ever_bulk::BulkError>(())
```

Pass an empty JSON object for the default policy. The host authorizes requests and supplies transactions. Serde serializes plans and serde_json exposes arbitrary input fields without imposing a resource schema. See the [common specification](../../spec/bulk/README.md).
