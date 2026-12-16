# @ever-co/webhook-signature

Sign the exact delivery bytes with one or more live keys. Pass whole Unix seconds explicitly. Strings use UTF-8. Keys are used as supplied, including strings that happen to look like base64.

```ts
import { signWebhook, verifyWebhook } from '@ever-co/webhook-signature';

async function deliver(body: Uint8Array, key: Uint8Array, now: number) {
  const header = await signWebhook(body, [key], now);
  return verifyWebhook(body, header, key, now);
}
```

Sign in current-to-previous order during rotation. A missing or empty signing key fails the entire operation with `WEBHOOK_SIGN_FAILED`. Verification returns false on failure and uses Web Crypto to check every valid digest. The default window includes 300 seconds on either side of the receiver clock. Set a smaller window explicitly when appropriate.

Read raw bytes before parsing the body. Bound header and payload size at the transport, use a trusted clock, and deduplicate by a stable event ID after verification. A valid signature can arrive more than once. Keep header names, key selection and rotation policy in the host.

[Wire format and examples](https://github.com/ever-co/primitives/tree/develop/spec/webhook-signature)
