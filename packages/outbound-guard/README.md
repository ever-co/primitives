# @ever-co/outbound-guard

Check the destination of a server-side HTTP request without performing I/O inside the package. Supply an address resolver that returns all answers. The host owns the time limit, transport and redirect policy.

```ts
import { resolveOutboundTarget, type AddressResolver } from '@ever-co/outbound-guard';

async function preflight(raw: string, resolve: AddressResolver) {
  const decision = await resolveOutboundTarget(raw, resolve);
  if (!decision.ok) throw new Error(decision.code);
  return decision;
}
```

Connect only to one of the returned addresses. Use the returned URL for the HTTP authority and TLS certificate verification. A fresh lookup can return different addresses. Avoid automatic redirects, untrusted proxies and reusing a connection for an unapproved destination. Check every redirect and retry separately. A preflight alone cannot enforce the transport.

HTTPS uses port 443 by default. Set `allowHttp: true` only for an explicitly supported HTTP use case. An explicit `allowedPorts` list replaces the standard port default. It cannot authorize private addresses.

`publicAddressFamily` returns 4, 6 or null for a resolver address. `isPublicAddress` reports the same decision as a boolean. See the [policy and offline examples](https://github.com/ever-co/primitives/tree/develop/spec/outbound-guard).
