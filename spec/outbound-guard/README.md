# Outbound target policy

The [portable cases](vectors/targets.json) use a synthetic resolver. No network access is required. Each address is either eligible for a public connection, with family 4 or 6, or refused. The target cases also specify the only permitted resolver call and the exact refusal code. A null code means approval.

1. Parse one absolute web URL using the URL standard. Reject credentials, controls, backslashes, whitespace, unsupported schemes and ports outside the configured list. HTTPS on its standard port is the default.
2. Check normalized literals directly. Reject special-use names, single labels, empty labels and common private suffixes before lookup. Compare names in lower-case ASCII after IDNA conversion and removal of one terminal dot.
3. Accept only strict decimal IPv4 or complete unscoped IPv6 addresses. Exclude private and special-use networks. Limit IPv6 to global unicast outside protocol assignment and documentation space, with explicit handling of mapped IPv4 and 6to4. Both forms must contain a public IPv4 address. Refuse translation prefixes by default. This is a conservative policy and can exclude some globally reachable special-purpose addresses.
4. Ask the injected resolver once for every address of a named host. Refuse an empty result, errors, invalid records, family mismatches and mixed public and private results. Copy the approved addresses into an immutable decision.
5. The host must constrain the actual connection to that decision. Keep the original URL authority and TLS checks, disable automatic redirects, and reapply the policy at each hop.

Network classifications follow the IANA special-purpose registries for [IPv4](https://www.iana.org/assignments/iana-ipv4-special-registry/) and [IPv6](https://www.iana.org/assignments/iana-ipv6-special-registry/). Network operators still need independent egress controls.
