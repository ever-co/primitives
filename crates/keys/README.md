# ever-keys

Ed25519 signing keys and the one compact JWS format. Use this crate with the [shared contract](https://github.com/ever-co/primitives/tree/develop/spec/keys). The host supplies the seed: this crate never reads an entropy source.

```rust
use ever_keys::{SigningKey, jws};
# fn example() -> Result<(), Box<dyn std::error::Error>> {
let key = SigningKey::from_seed_b64("AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=")?;
let token = jws::sign(&key, key.kid(), Some("doc+jwt"), &serde_json::json!({"a": 1}))?;
let decoded = jws::decode(&token)?;
decoded.verify(&key.verifying_key(), key.kid(), Some("doc+jwt"))?;
assert_eq!(decoded.claims["a"], 1);
assert_eq!(decoded.header["kid"], key.kid());
# Ok(())
# }
# example().unwrap();
```

A key is 32 seed bytes; its `kid` is the unpadded base64url of the first 16 bytes of the SHA-256 of its public key, so the same key always carries the same id. The seed is held by `ed25519-dalek`, which zeroes it on drop, and never appears in `Debug` output.

A seed is canonical padded standard base64 of exactly 32 bytes after the surrounding whitespace is removed; anything else is `KEY_BAD_SEED`. A public key is canonical unpadded base64url of a valid curve point (`KEY_BAD_PUBLIC_KEY`), and the identity point is reported by `VerifyingKey::is_weak` so the host can refuse a forgeable key. Signatures and every part of a compact JWS must be canonical unpadded base64url: padding, the standard alphabet, white space or stray low bits is a malformed document or an invalid signature, never a curve question.

`jws::sign` puts `alg`, `kid` and `typ` in the protected header and writes both JSON parts in lexicographic member order with no white space, which is what makes one token verify the same way in both runtimes. `jws::decode` splits and parses without trusting anything; `DecodedJws::verify` then checks `alg`, `crit`, `typ` and `kid` before it spends any curve work on the signature, strictly (a malleable signature is refused).

Two rules are stricter than the platform code this replaces, on purpose. Every base64url is checked by re-encoding it, so padding, the standard alphabet, white space and a stray low bit are refused wherever they appear. And the sorted member order of a signed document is written by this crate rather than left to a JSON library's map order, which any other package in the same build can change. `jws::sign`, `jws::decode` and `DecodedJws::verify` return `JwsError`; the seed, signature and public-key functions return `KeyError`. The [shared contract](https://github.com/ever-co/primitives/tree/develop/spec/keys) records both rules and the weak-key rule.

Error codes: `KEY_BAD_SEED`, `KEY_BAD_PUBLIC_KEY`, `KEY_INVALID_SIGNATURE`, `JWS_MALFORMED`, `JWS_UNSUPPORTED_ALGORITHM`, `JWS_UNEXPECTED_TYPE`, `JWS_UNEXPECTED_KID`, `JWS_INVALID_SIGNATURE`, `JWS_PAYLOAD_NOT_OBJECT`. The codes are the wire contract of the TypeScript twin; a claim set, a document type and a key store stay with the host.
