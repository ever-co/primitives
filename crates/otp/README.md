# ever-otp

Verify a six-digit authenticator response using the [shared profile](https://github.com/ever-co/primitives/tree/develop/spec/otp). Supply the current Unix time in milliseconds and the last accepted step for the current enrollment.

```rust
use ever_otp::{normalize_totp_code, time_step_at};
assert_eq!(normalize_totp_code("001 234"), "001234");
assert_eq!(time_step_at(59_999), Ok(1));
assert_eq!(time_step_at(60_000), Ok(2));
```

A successful match returns a step, including zero. Consume it with a conditional write scoped to the current enrollment before granting access. Store only recovery digests. Remove a matching digest atomically and invalidate previous sets on replacement. Rate limits and authentication state belong to the caller. Never log enrollment URIs, seeds or codes.

Supply fresh, independent bytes from a cryptographically secure source for enrollment and recovery. Returning `None` or the wrong number of bytes fails the operation. `data-encoding` enforces canonical Base32. `hmac` and `sha1` implement the authenticator interoperability profile. `sha2` computes recovery digests. `ctutils` compares fixed-length values and `zeroize` clears temporary key buffers on drop. Protect returned strings and caller-owned copies separately.
