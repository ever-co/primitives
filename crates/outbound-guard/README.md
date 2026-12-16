# ever-outbound-guard

Preflight a public HTTP destination with an injected resolver. The default allows HTTPS on port 443. Supply all answers. A failed, empty, mixed or inconsistent result denies the connection.

```rust
use ever_outbound_guard::{OutboundPolicy, ResolvedAddress, ResolutionFailed, resolve_outbound_target};

async fn check() {
    let no_dns = |_| std::future::ready(Err::<Vec<ResolvedAddress>, _>(ResolutionFailed));
    let decision = resolve_outbound_target("https://localhost/", no_dns, OutboundPolicy::default()).await;
    assert!(decision.is_err());
}
```

Connect only to a returned address. Preserve the approved URL authority, validate TLS and recheck redirects and retries separately. The host owns the time limit, proxy configuration and HTTP transport. Do not resolve the destination again when connecting.

The `url` crate provides web URL parsing and host normalization. The [shared policy](../../spec/outbound-guard/README.md) defines the supported destinations.
