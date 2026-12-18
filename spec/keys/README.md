# Ed25519 keys and compact JWS

The [shared vectors](vectors/keys.json) carry the cases. Their provenance is recorded in the file:
RFC 8037 Appendix A.1-A.5 supplies the published key, JWK thumbprint and the published JWS; the rest
comes from Node/OpenSSL applying the rules below. No expected value in that file was produced by the
Rust crate, and none may be regenerated from it.

## Bytes and their text forms

A key seed is 32 bytes. A key public value is 32 bytes of the Ed25519 curve, in the little-endian
form of RFC 8032. Base64url is RFC 4648's URL-and-filesystem alphabet with no padding, and it is
canonical: re-encoding the decoded bytes must return the original text, so padding, the `+` and `/`
of standard base64, white space and nonzero leftover bits are all refused. Standard base64 (RFC 4648,
padded) is used for a seed only, so `+` and `/` are legal there and `-` and `_` are not.

Whitespace around a seed is removed first: ECMAScript `String.trim`'s set, which is every Unicode
whitespace character except U+0085 NEL, plus U+FEFF at each end. A seed that is not canonical padded
standard base64 of exactly 32 bytes is refused with `KEY_BAD_SEED`; a public value that is not
canonical base64url of a valid curve point is refused with `KEY_BAD_PUBLIC_KEY`.

## Key id

`kid = base64url(first 16 bytes of SHA-256(public key bytes))`. RFC 7515 section 4.1.4 keeps `kid`
opaque; this is the derivation both twins use, so the same key always carries the same id and it can
be recomputed from the JWK `x` member alone. A key id is never validated, escaped or normalized: what
a `kid` means belongs to the key store.

## JWK export and thumbprint

`x` is the canonical base64url of the public bytes. The JWK carries only RFC 8037 members: `kty`
`OKP`, `crv` `Ed25519`, `alg` `EdDSA`, `use` `sig`, `kid`, `x`. The JWK Thumbprint of RFC 7638 section
3 is `base64url(SHA-256({"crv":"Ed25519","kty":"OKP","x":"<x>"}))` — members in lexicographic order,
no white space. RFC 8037 A.3 publishes the value for the example key, and the vectors use it.

The identity point (`x` = 43 `A`) is a valid encoding and a forgeable key: it is reported as weak so
the host can refuse it. Node/OpenSSL accepts it and rejects a zero signature under it, which the
vectors record.

## Compact JWS

Three canonical base64url parts, `header.payload.signature`, at most 65 536 characters. The header and
the payload must each decode to a JSON **object**; a scalar, an array or non-JSON text is
`JWS_MALFORMED`. An empty signature part is a canonical encoding of zero bytes, so the document decodes
and fails as a signature.

Both JSON parts are serialized in lexicographic order of member names by UTF-8 bytes, with no white
space, and with the standard JSON escapes (`\b \f \n \r \t \\ \"` and `\u00XX` for the other control
characters; other characters stay as UTF-8). Sorting is normative: a document signed by one twin
verifies in the other only because the member order is fixed. Duplicate members take the last value,
which is what both `JSON.parse` and a map insert do.

Signing puts `alg` `EdDSA`, `kid` and (when the caller names one) `typ` in the protected header, and
signs `<header b64>.<payload b64>` with Ed25519. A payload that is not a JSON object is refused
(`JWS_PAYLOAD_NOT_OBJECT`). Verification runs in this order and reports the first rule that fails:
three canonical parts and JSON objects; `alg` is `EdDSA` and there is no `crit` member; the `typ` the
caller expects; the `kid` the caller's key carries; then the signature, strictly — a malleable
signature is refused, and so is a non-canonical encoding of it. There is no detached or general JWS
form and no external AAD: the "empty AAD" case in the vectors is the document whose protected header
carries nothing beyond `alg` and `kid`, which is signed and verified exactly like any other.

The vectors also carry RFC 8037 A.4's published JWS, whose payload is plain text. This contract
refuses it as `JWS_MALFORMED`: a document here is a claim set. Its signature is still verified
separately, against the RFC's own signing input, so the curve behaviour stays pinned by an
independent source.

## Codes

| Code | Means |
| --- | --- |
| `KEY_BAD_SEED` | the seed is not canonical base64 of 32 bytes |
| `KEY_BAD_PUBLIC_KEY` | not canonical base64url of a valid point |
| `KEY_INVALID_SIGNATURE` | a raw signature is non-canonical or does not verify |
| `JWS_MALFORMED` | not three canonical parts with JSON-object header and payload |
| `JWS_UNSUPPORTED_ALGORITHM` | `alg` is not `EdDSA`, or `crit` is present |
| `JWS_UNEXPECTED_TYPE` | `typ` is not what the caller expects |
| `JWS_UNEXPECTED_KID` | the header names another key |
| `JWS_INVALID_SIGNATURE` | the signature does not verify |
| `JWS_PAYLOAD_NOT_OBJECT` | a payload that cannot be signed |

Each code passes `ever-errors`' code rule (ASCII uppercase and digits, single underscores) and is the
same string the TypeScript twin throws in its `DomainError`.

## Divergences from the platform code this replaces

Recorded here because they change what a consumer may submit, not what a key means.

- **Canonical encodings, kept strict.** Every base64url this contract reads is checked by decoding it
  and re-encoding the bytes: a public value, and each of a compact JWS's three parts including the
  signature. So padding, the standard alphabet, white space and stray low bits are refused wherever
  they appear — `KEY_BAD_PUBLIC_KEY` for a public value, `JWS_MALFORMED` for a document part,
  `KEY_INVALID_SIGNATURE` for a raw signature. The platform checks only the signature part for unpadded
  base64url and never compares the re-encoded text, so a document that carries padding or stray low
  bits anywhere else verifies today and is refused here. Nothing this contract signs stops verifying;
  re-sign anything a lenient writer produced elsewhere.
- **The member order of a signed document is written by the implementation, not by its JSON library.**
  Signing emits both JSON parts itself — members ordered by name bytes, no white space, the standard
  escapes — because the ordering of a JSON dependency's map can be changed by any other package in the
  same build, and a token must not change shape because of a dependency another package chose.
  Verification does not rewrite the document first: the bytes the sender put in the token are the bytes
  the signature covers, so a hand-made document whose members are in another order fails as
  `JWS_INVALID_SIGNATURE` rather than as a curve question. Refusing the foreign document is the safe
  side of the rule that a document one runtime signs must be reproducible byte-for-byte by the other
  runtime and by a third implementation.
- **The identity point is reported, never trusted.** `x` of 43 `A` is a valid encoding of RFC 8032
  section 6.1's identity point, under which every signature is forgeable; `VerifyingKey::is_weak`
  reports such a key wherever the key is loaded or verified, so the key store or the manifest check can
  refuse it. This crate generates no keys, so it never claims to prevent a weak key from being created,
  only to keep one from being trusted silently.
- **Which error type a function returns.** The key functions return `KeyError`: `SigningKey::from_seed`,
  `SigningKey::from_seed_b64`, `SigningKey::sign_b64`, `VerifyingKey::from_x`, `VerifyingKey::verify_b64`.
  The JWS functions return `JwsError`: `jws::sign`, `jws::decode`, `DecodedJws::verify`,
  `DecodedJws::verify_signature`. The platform's `sign` names its key error today, so every call site
  that spells the error type changes at adoption; the code strings above are unchanged by that move.

## Vector file

`vectors/keys.json` holds `provenance`, `keys`, `signatures`, `jws`, `malformed`, `badKeys` and
`weakKey`. Its generator, `tools/gen-keys-vectors.mjs`, stays in the repo as the provenance of every
value it writes: `node tools/gen-keys-vectors.mjs` reproduces the file from Node/OpenSSL.

A key row is `name`, `seed` (standard base64, padded), `seedB64` (the same value the test
passes in), `publicKeyX`, `kid`, `thumbprint`, `jwk`. A signature row is `name`, `key`, `message`,
`signature` (canonical unpadded base64url), `valid`, `source`. A JWS row is `name`, `key`, `typ`,
`claims`, `token`, `valid`, `header` (the decoded protected header), `source`, and for a refused
document `expectedCode`. A malformed row is `name`, `token`, `expectedCode`, and when the document
does decode `decodes: true` plus `signatureVerifiesUnder` naming the key whose signature the truncated
or reordered parts still carry. A `badKeys` row is `name` with either `seedB64` or `x`, and
`expectedCode`. `weakKey` records the identity point and what Node/OpenSSL does with it.

## Reproducing the values in the TypeScript twin

| Vector group | How `@ever-co/keys` reproduces it |
| --- | --- |
| seed → public → `kid` → thumbprint | `createPrivateKey({key: PKCS8 prefix + seed, format: 'der', type: 'pkcs8'})`, `createPublicKey`, SPKI DER's last 32 bytes as `x`, `kid = base64url(createHash('sha256').update(pub).digest().subarray(0, 16))`, thumbprint as RFC 7638 §3 |
| raw signatures | `sign(null, message, key)` / `verify(null, message, publicKey, sig)`, then canonical base64url of the 64 bytes |
| compact JWS | canonical JSON (sorted member names, no white space), `base64url` of both parts, `sign(null, signingInput, key)`, `verify(null, signingInput, publicKey, sig)` |
| refusals | the rules above: canonical re-encode check, three parts, JSON objects, `alg`/`crit`/`typ`/`kid` before the signature |
| published RFC 8037 values | quoted from RFC 8037 A.1-A.5; `verify` must accept them and the thumbprint must equal A.3 |

The fixed test key is RFC 8037 A.1's (`d` = `nWGxne/9WmC6hEr0kuwsxERJxWl7MmkZcDusAxyuf2A`), plus
seeds `0x00..0x1f`, `0x07` repeated and `0xff` repeated. All are test material; no production key
belongs in a vector.
