# ever-redaction

Use different filters for structured data and free text. Allowlist public fields first and limit input sizes at the log boundary. Pattern matches are heuristic and can hide ordinary words or miss sensitive data.

```rust
use ever_redaction::{redact_body, redact_string, redact_secret_url};
use serde_json::json;

let safe = redact_body(&json!({"id": 2, "password": "example"}));
assert_eq!(safe, json!({"id": 2, "password": "[REDACTED]"}));
assert_eq!(redact_string("abcdef", &["abcd","cdef"]), "[REDACTED]");
assert_eq!(redact_secret_url("?token=test"), "?token=[redacted]");
```

`redact_headers` accepts additional sensitive names. Body filtering stops at 64 nested containers. `scan_for_secrets` returns UTF-16 offsets after normalization and only a constant sample. Use `redact_secrets` for the text itself, `redact_secret_value` for recorded metadata and `redact_error_text` for diagnostic messages. `redact_generation_text` takes ownership of a JSON report and filters selected fields.

`serde_json` preserves structured records, `regex` applies fixed recognition rules and `unicode-normalization` supplies the same NFKC tables as the TypeScript runtime. See the [shared specification](../../spec/redaction/README.md).
