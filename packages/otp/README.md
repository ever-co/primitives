# @ever-co/otp

Verify authenticator codes and prepare enrollment and recovery data. Requires Web Crypto. Provide the current Unix time in milliseconds and a cryptographically secure source of fresh bytes when creating new material.

```ts
import { matchingTimeStep } from '@ever-co/otp';

const step = await matchingTimeStep(seed, submittedCode, nowMs, lastAccepted);
if (step !== null) {
  // Check the enrollment version and advance the stored step in one transaction.
  return await consumeStepOnce(step);
}
return false;
```

The [specification](../../spec/otp/README.md) defines the six-digit profile and the accepted time window. Step zero is valid. The defaults use 20 fresh bytes per seed and ten recovery codes per batch. Pass an entropy source such as `size => globalThis.crypto.getRandomValues(new Uint8Array(size))` to `generateTotpSecret` and `generateRecoveryCodes`. Never reuse a test source for enrollment.

Protect the enrollment address like the seed itself. Exclude both from logs and analytics. Store only recovery digests. Consume a matched digest using an atomic, versioned update. Isolate attempts by account and current enrollment and rate limit them at the application boundary. An in-memory comparison alone does not prevent concurrent reuse.
