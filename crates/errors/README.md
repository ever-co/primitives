# ever-errors

Domain errors share the [wire contract and vectors](../../spec/errors/README.md) with `@ever-co/errors`. Serde provides safe decoding and serialization without choosing a transport. Use the validated constructor and inspect errors via the read-only accessors.

```rust
use ever_errors::{DomainError, ErrorDetails};

let error = DomainError::new("HOLD_EXPIRED", "Reservation expired", ErrorDetails::new())?;
assert_eq!(error.code(), "HOLD_EXPIRED");
# Ok::<(), ever_errors::InvalidError>(())
```

Include the code, message and details when encoding an error. The decoder rejects unknown fields, invalid codes and nested details. Details have JSON number semantics. Send exact decimal amounts as strings.
