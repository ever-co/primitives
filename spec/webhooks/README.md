# Webhook endpoint targets

The [shared vectors](vectors/targets.json) carry the cases. An address judgement is never invented
here: every address in the file names the row of `spec/outbound-guard/vectors/targets.json` that
carries it (family 4 or 6 is public unicast, family null is refused), and that file is written against
the IANA special-purpose registries for [IPv4](https://www.iana.org/assignments/iana-ipv4-special-registry/)
and [IPv6](https://www.iana.org/assignments/iana-ipv6-special-registry/). URL shape was read off Node's
WHATWG URL parser, the same standard the TypeScript twin uses. No expected value was produced by the
Rust crate.

## URLs

A target URL is at most 2048 characters. It is parsed as the URL standard parses it, which is also
what decides the host that gets resolved and the port: the scheme is lower-cased, a host name is
IDNA-converted and lower-cased, an IPv6 host is bracketed and normalized, an IPv4 host may be
rewritten from the forms the standard accepts, and an explicit port equal to the scheme's default is
normalized away (the port of `https://host:443/` is 443 either way). Both twins must compare the same
normalized host and port, so the vectors carry them.

User info in the URL is refused (`CREDENTIALS`). Any other scheme than `https` is refused
(`INSECURE_URL`).

## Registration and delivery

`registration` is the strict check of the URL an operator saves: `https`, a port of 443 or 8443, no
fragment, no user info, at most 2048 characters, and an IP literal only when the address is public
unicast. `delivery` is the same shape rechecked before every attempt, where any port is accepted and a
fragment is part of the URL to fetch. A host name is not judged at either step: `ever-outbound-guard`
judges it when it resolves it, and the resolver answer must be public, so a name that resolves
differently later is caught there and not here.

## Addresses

Public unicast means what `ever-outbound-guard` already says it means, including its refusal of the
deprecated IPv4-compatible `::/96`, IPv4-translated `::ffff:0:0/96`, NAT64 and Teredo forms, and of
`100.64.0.0/10`, `192.0.0.0/24`, `198.18.0.0/15`, the documentation ranges, multicast, reserved and
unspecified addresses.

The development door is one input: with it open, plain `http`, any port and **loopback** addresses are
admitted — `127.0.0.0/8`, `::1`, and a loopback address carried inside an IPv6 literal
(`::ffff:127.0.0.1`, `::7f00:1`, `::ffff:0:7f00:1`). Every other non-public address stays refused with
the door open, so a worker that accepts the door cannot deliver into its own network. Reading the door
from configuration and deciding it against the process bind is host work, not a primitive's.

The loopback-carried forms above are the one place this contract admits an address inside a prefix
`ever-outbound-guard` refuses, and it is only ever loopback: it matches the platform rule it replaces,
and the vectors mark each such row with `loopback: true` and a `basis` naming RFC 6052 rather than
leaving it to be noticed in a diff.

## Codes

| Code | Means | Platform's own code today |
| --- | --- | --- |
| `URL_TOO_LONG` | more than 2048 characters | `too_long` |
| `INVALID_URL` | unparseable, no host, or a fragment at registration | `invalid_url` |
| `INSECURE_URL` | scheme is not `https` (nor `http` through the door) | `insecure_url` |
| `PORT_NOT_ALLOWED` | a port outside 443/8443 at registration | `port_not_allowed` |
| `CREDENTIALS` | the URL carries user info | `invalid_url` (split out) |
| `ADDRESS_REFUSED` | the address is not public unicast (nor loopback through the door) | `ssrf_blocked` |

`INVALID_URL`, `CREDENTIALS` and `ADDRESS_REFUSED` are the codes `ever-outbound-guard` already uses;
the other three are the webhook-only rules. All pass `ever-errors`' code rule, and the TypeScript twin
returns the same strings.

## Divergences from the platform code this replaces

Recorded here because they change what a consumer may register, not what an address means.

- **IPv4-compatible and IPv4-translated literals are refused, and that is a behaviour change.** The
  platform judges the IPv4 inside such a literal, so `https://[::8.8.8.8]/` is accepted today. This
  contract answers `ADDRESS_REFUSED`, because `ever-outbound-guard` — the crate this policy delegates
  to — refuses the deprecated IPv4-compatible `::/96` and the IPv4-translated `::ffff:0:0/96` outright
  (RFC 4291 deprecated the first). One address policy for the fleet is worth more than accepting a
  literal form no client sends, and a host that means that address writes `https://8.8.8.8/`.
  `https://[2002:808:808::]/`, the same IPv4 carried in 6to4, which `ever-outbound-guard` does allow,
  stays approved: both cases are in the vectors.
- **The codes are the kit's names, not the platform's history.** The table above is the translation a
  consumer needs. Two strings move observably: `ssrf_blocked` becomes `ADDRESS_REFUSED`, and user info,
  reported today as the generic `invalid_url`, becomes `CREDENTIALS`. Anything that branches on the old
  strings — a log matcher, a metric label, receiver-facing text — is part of the adoption, and finding
  those matches is its first step, not a later one.

## Vector file

`vectors/targets.json` holds `provenance`, `loopbackNames` (the addresses the door admits),
`targets` and `headers`. Its generator, `tools/gen-webhooks-vectors.mjs`, stays in the repo as the
provenance of every value it writes: `node tools/gen-webhooks-vectors.mjs` reproduces the file from the
WHATWG URL parser and the published ranges each row names. A target row is `name`, `url`, `at`
(`registration` or `delivery`), `door`, `expectedCode` (null when the target is approved),
`expectedHost` (null when the URL names an
address), `expectedPort`, and for an address literal `address`: `literal` as the URL standard
normalizes it, `family` (4 or 6, what the literal is, not whether it may be dialed), `loopback` (only
when true) and `basis`, the published range or shared vector row the judgement comes from. A header
row is `name`, `headers` (the pairs the host supplies, in order), `wanted`, and `expectedValue` (null
when the field is absent).

## Header fields

A delivery header is looked up among the pairs the host supplies. Field names compare as RFC 9110
section 5.1 says: case-insensitive in ASCII only — an ASCII case fold, not a Unicode one, and the name
is not trimmed. The first matching field wins. Header names themselves belong to the delivery adapter,
so the vectors use neutral names (`X-Signature-256`, `X-Delivery-Id`) instead of any product's.
