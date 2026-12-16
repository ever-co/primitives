# AES-256-GCM storage envelopes

The caller selects a format and supplies a raw 32-byte key. Sealing also requires a fresh, unique nonce for this key. Opening requires an exact match to the selected format. The library treats the payload as bytes, including empty and non-text payloads. It never interprets cleartext as a stored secret.

| Profile | Stored representation | Nonce length |
| --- | --- | --- |
| packed | Standard padded base64 of nonce, authentication tag and ciphertext | 12 bytes |
| prefixed | Literal `enc::v1::` followed by the packed representation | 12 bytes |
| url | Unpadded URL-safe base64 of nonce, authentication tag and ciphertext | 12 bytes |
| hex | Three lowercase hexadecimal fields for nonce, authentication tag and ciphertext, separated by colons | 16 bytes |
| bound | Five colon-separated fields for prefix, key source, nonce, authentication tag and ciphertext | 12 bytes |

Every authentication tag is 16 bytes. For a bound record the last three fields are unpadded URL-safe base64. The caller supplies the expected prefix, source and the original nonempty additional authenticated data (AAD) as bytes. Each label consists of one or more ASCII letters, digits, hyphens or underscores. There is no automatic source selection. A host must check permitted sources and derive the correct keys separately. Prefix and source remain routing metadata. Preserve the original context bytes and never infer trust from a header.

Key lookup, rotation, derivation, generating fresh nonces, record size limits, compression and text encoding belong to the host. A caller must enforce size limits before opening untrusted input. Never reuse a nonce under a key. Never reuse a test key or test nonce in a real installation. Use a separate key per purpose when the format cannot bind a context.

Use canonical encodings. Reject malformed or alternate spellings, mismatched routing data and authentication failures. A failure to open returns `ENVELOPE_OPEN_FAILED`. Sealing failures return `ENVELOPE_SEAL_FAILED`. Errors never include the secret, key, record or implementation-specific exception. Copy input bytes before asynchronous work.

[Portable examples](vectors/envelopes.json) contain synthetic fixtures only. Byte inputs use lower-case hexadecimal. Each success case must match the exact stored string and recover the original bytes. Change one byte of the key, nonce, tag, body or associated context and the same record must fail authentication.
