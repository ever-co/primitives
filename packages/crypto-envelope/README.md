# @ever-co/crypto-envelope

Seal and open binary records using AES-256-GCM through Web Crypto in a secure context. Match the application's existing [wire format](https://github.com/ever-co/primitives/tree/develop/spec/crypto-envelope).

```ts
import { sealEnvelope, openEnvelope } from '@ever-co/crypto-envelope';

async function roundTrip(key: Uint8Array, value: Uint8Array, context: Uint8Array) {
  const format = { prefix: 's1', source: 'primary', aad: context };
  const nonce = crypto.getRandomValues(new Uint8Array(12));
  const stored = await sealEnvelope(value, key, nonce, format);
  return openEnvelope(stored, key, format);
}
```

Generate a fresh nonce in the host for every encryption and follow a per-key usage and rotation policy. A repeated nonce under the same key can compromise the protected data. The raw key must contain 32 bytes. Keep key derivation and size limits in the host. For new records, bind the record identity and purpose as additional authenticated data.

Treat the profile as trusted configuration. The prefix and source are routing labels. Confirm them against local policy and derive distinct keys for distinct purposes. A failure to open never returns the input or partial plaintext.
