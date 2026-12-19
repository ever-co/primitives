# ever-webhooks

Where a webhook endpoint may be registered and where a delivery may still be attempted. Pair it with
`ever-webhook-signature` (the delivery bytes) and `ever-outbound-guard` (the address judgement and
the resolver step); this crate adds only the webhook URL shape. The [shared contract](https://github.com/ever-co/primitives/tree/develop/spec/webhooks) carries the cases.

```rust
use ever_webhooks::{Refusal, Target, delivery_target, registration_target};
# fn example() -> Result<(), ever_webhooks::Refusal> {
assert_eq!(
    registration_target("https://hooks.example.com/orders", false)?,
    Target { host: Some("hooks.example.com".to_owned()), port: 443 },
);
assert_eq!(delivery_target("http://127.0.0.1:9000/x", true)?.port, 9_000);
assert_eq!(
    registration_target("https://10.0.0.5/x", false),
    Err(Refusal::AddressRefused),
);
# Ok(())
# }
# example().unwrap();
```

`registration_target` is the strict check of a URL an operator saves: `https`, a port of `ENDPOINT_PORTS` (`443`, `8443`), no user info, no fragment, at most `MAX_URL_LEN` (2048) characters, and an IP literal only when it is public unicast. `delivery_target` is the same shape rechecked before every attempt, where any port is accepted and a fragment is part of the URL to fetch — a name that resolves differently later is caught by the resolver step, not here.

The development door is one boolean you pass in: with it open, plain `http`, any port and loopback addresses (`127.0.0.0/8`, `::1`, and either carried inside an IPv6 literal) are admitted; every other non-public address stays refused. Reading the door from an environment variable and deciding it against the process bind is host work.

Two behaviours differ from the platform code this replaces, and the [shared contract](https://github.com/ever-co/primitives/tree/develop/spec/webhooks) records both. An IPv4-compatible literal such as `https://[::8.8.8.8]/` is refused with `ADDRESS_REFUSED`, because the address judgement is `ever-outbound-guard`'s and that crate refuses the whole deprecated `::/96`. And two codes changed name: `ssrf_blocked` is now `ADDRESS_REFUSED`, and user info is `CREDENTIALS` instead of the generic `INVALID_URL`.

Error codes: `URL_TOO_LONG`, `INVALID_URL`, `INSECURE_URL`, `PORT_NOT_ALLOWED`, `CREDENTIALS`, `ADDRESS_REFUSED`. Header names belong to the delivery adapter: `find_header` compares the names the host passes in as RFC 9110 does, case-insensitively in ASCII, first match wins.
