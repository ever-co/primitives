# ever-idempotency

Classify retries and compute a request fingerprint using the [shared contract](../../spec/idempotency/README.md).

```rust
use ever_idempotency::{HttpRequest, build_request_hash};
use serde_json::json;

let body = json!({"qty": 2, "sku": "A"});
let request = HttpRequest { method: "POST", path: "/items", body: Some(&body), ..Default::default() };
let fingerprint = build_request_hash(request)?;
assert_eq!(fingerprint.len(), 64);
# Ok::<(), Box<dyn std::error::Error>>(())
```

The host authenticates the caller, scopes each claim and atomically obtains ownership before doing the work. A preflight result permits a claim attempt only. Treat pending and unknown outcomes as busy. Limit request bytes before decoding. Use strings for exact amounts, large identifiers and integers outside the safe range. Canonical strings may contain sensitive data. Keep them out of logs.

The crate uses `serde_json` for JSON values, `ryu-js` for ECMAScript number formatting, `sha2` for request digests, `time` for offset timestamps and `url` for form decoding. No network, storage or runtime is required.
