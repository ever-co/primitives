# ever-webhook-signature

Authenticate the exact delivery bytes with HMAC-SHA256. Use this crate with the [shared wire format](https://github.com/ever-co/primitives/tree/develop/spec/webhook-signature). The host supplies the clock, active keys and original payload.

```rust
use ever_webhook_signature::{sign_webhook, verify_webhook, WEBHOOK_TOLERANCE_SECONDS};
# fn example() -> Result<(), ever_webhook_signature::SignatureError> {
let header = sign_webhook(b"hello", &[b"current", b"previous"], 500)?;
assert!(verify_webhook(b"hello", &header, b"previous", 800, WEBHOOK_TOLERANCE_SECONDS));
assert!(!verify_webhook(b"hello", &header, b"current", 801, WEBHOOK_TOLERANCE_SECONDS));
# Ok(())
# }
# example()?;
# Ok::<(), ever_webhook_signature::SignatureError>(())
```

The `hmac` and `sha2` crates supply the message authentication algorithm and verification. Every well-formed candidate is checked. Keep keys as their original bytes. For a text key use its UTF-8 bytes directly.

Require a trusted clock, bound input sizes and deduplicate by a stable event ID. The delivery adapter owns header names and the list of active keys. An empty key or a noncanonical timestamp fails verification.
