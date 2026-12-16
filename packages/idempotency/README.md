# @ever-co/idempotency

Classify a retry, compute a request fingerprint and bound the response saved for replay. The host owns the claim, expiry and storage transaction.

```ts
import { buildRequestHash, planIdempotentRequest } from '@ever-co/idempotency';

const request = { method: 'POST', path: '/items', body: { count: 2 } };
const requestHash = await buildRequestHash(request);
const plan = planIdempotentRequest({
  method: request.method, key: 'request-001', required: true, requestHash,
  claim: { outcome: 'IN_FLIGHT', retryAfterMs: 200 },
});
// Return a retry delay without executing the operation.
```

Use Web Crypto by default. Synchronous hosts can inject a SHA-256 function as the second argument to either hash builder. It must take the UTF-8 text represented by the supplied string and return 64 lowercase hexadecimal digits. Never log the canonical request body.

Pass plain JSON, valid UTF-8 bytes or dates. Set byte limits on incoming requests before parsing. Invalid canonical data raises `IDEMPOTENCY_REQUEST_INVALID`. A malformed digest or unavailable Web Crypto raises `IDEMPOTENCY_HASH_FAILED`.

[Retry contract and examples](https://github.com/ever-co/primitives/tree/develop/spec/idempotency)
