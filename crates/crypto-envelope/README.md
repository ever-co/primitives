# ever-crypto-envelope

Use the [shared storage formats](https://github.com/ever-co/primitives/tree/develop/spec/crypto-envelope) from Rust. The host supplies a 32-byte key, a fresh nonce per encryption and the expected record context. Key derivation, rotation, input limits and storage remain host responsibilities.

```rust
use ever_crypto_envelope::{seal_envelope, EnvelopeError, Format};

fn seal_record(key: &[u8; 32], fresh_nonce: &[u8; 12], body: &[u8], context: &[u8])
    -> Result<String, EnvelopeError>
{
    let profile = Format::Bound { prefix: "s1", source: "primary", aad: context };
    seal_envelope(body, key, fresh_nonce, profile)
}
```

Never reuse a nonce under the same key. Verify which sources and contexts are allowed before opening a record. The labels are routing metadata. Preserve the authenticated bytes exactly.

The aes-gcm crate supplies authenticated encryption and validation for the two historical nonce lengths. The base64 crate implements the standard and URL-safe encodings. This library never chooses a key, generates a nonce or retries a failed open as plaintext.
