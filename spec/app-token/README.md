# App identity verification

The input consists of the compact JWT from `X-Ever-Identity`, a trusted JSON Web Key Set, a scope and a clock reading in whole Unix seconds. The caller supplies all four. Verification performs no I/O.

1. Accept at most 16 KiB of compact unpadded base64url. Require three parts and a JSON header with only `alg`, `typ` and `kid`. Require ES256, `ever-identity+jwt` and a nonempty key ID.
2. Select exactly one public P-256 signing key with this ID and algorithm. Verify the 64-byte signature with ES256 over the first two encoded parts separated by a period. A missing key yields `unknown_key` for one refresh. Every other failure yields `invalid_identity`.
3. Match the gateway origin, the audience `app:<app ID>:<environment>` and the environment claim exactly. Require nonnegative integral timestamps. Accept up to 30 seconds of clock difference for issue and start times. Reject at or after expiry. The interval from issue to expiry is positive and at most 120 seconds. A service probe can have a shorter interval.
4. Require the workspace, subject, token ID, kind and an array of role names. A subject is a stable identifier. Only a person may have profile claims. The visitor subject and kind are both `nobody`. A visitor has no roles, session or actor. An actor names an agent or service acting on behalf of the subject.

## Portable cases

For each case in [identity.json](vectors/identity.json), shallowly overlay the case’s header, claims and scope on the corresponding defaults. Use its time if supplied. Generate a temporary P-256 pair, publish its public key under the default key ID, and sign each overlaid token with the same pair. Expect `ok` to match the case. Each successful identity must equal the overlaid claims. No fixture needs a stored signing key or a live gateway.
