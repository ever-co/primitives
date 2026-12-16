# Authenticator verification and recovery

The [examples](vectors/examples.json) use the public test material in [RFC 4226 Appendix D](https://www.rfc-editor.org/rfc/rfc4226.html#appendix-D) and [RFC 6238 Appendix B](https://www.rfc-editor.org/rfc/rfc6238.html#appendix-B). The sample key is the ASCII digits from 1 through 9 followed by 0, repeated twice. Take the last six digits of each time-based reference value, including any leading zeroes in that six-digit suffix. No production key belongs in test data.

## Encoding and enrollment

Use [RFC 4648 Base32](https://www.rfc-editor.org/rfc/rfc4648.html#section-6). Encode the exact byte view using uppercase letters and digits 2 through 7, with no padding. Decode either case with optional ASCII spaces. If padding is present it must be complete, terminal and necessary. Reject impossible lengths, nonzero leftover bits and non-ASCII symbols before case conversion. Empty input represents empty bytes.

The host provides a fresh 20-byte random value for each new enrollment. An existing authenticator seed may decode to 16 through 64 bytes. Remove colons and surrounding whitespace from each enrollment label component, reject empty parts and control characters, then percent-encode issuer and account separately. Keep the separating colon literal. The URI includes the canonical seed, issuer, algorithm SHA1, six digits and a 30-second period.

## Verification

A seed or typed code is limited to 256 UTF-16 code units before cleanup. Whitespace in a typed code follows ECMAScript whitespace and line terminators, including nonbreaking space. Recovery codes allow only ASCII letters and digits 2 through 7 after removing separators. A malformed code never reaches a digest operation.

- Use a nonnegative safe integer timestamp in Unix milliseconds. Divide by 30,000 and round down to the integer step. No function reads the clock.
- For typed codes, discard whitespace and hyphens. Require exactly six ASCII digits. Invalid text normalizes to an empty string.
- Verify using the standard HMAC-SHA-1 profile for authenticator interoperability. Check the current step, then the previous step when nonnegative, then the next. Inspect every eligible step and all six digits before returning the first matching step or null. A match of zero is valid.
- An optional previous accepted step must be a nonnegative safe integer or null. Reject an equal or older match. Recheck that condition in a single database write scoped to the current enrollment and its version. A read followed by an unconditional write cannot prevent concurrent reuse.
- Deny malformed verification inputs and unavailable cryptography. No outcome grants a session by itself. The caller must enforce throttling, identity, enrollment state and expiry.

## Recovery

Create ten recovery codes by default. Allow 1 through 100 per batch. Take ten independent random bytes per code from a caller-supplied cryptographic source. Encode each as four groups of four Base32 symbols. Reject duplicate output or incorrect byte counts without returning a partial batch.

Ignore whitespace and hyphens in typed recovery codes. Require exactly sixteen ASCII Base32 symbols. Hash the canonical uppercase ASCII text with SHA-256 and store only its lowercase hexadecimal digest. Scan a snapshot of up to 100 well-formed digests without stopping on the first match. An invalid list, malformed input or missing digest yields null. The host must consume a match atomically before accepting it. Invalidate the previous set on replacement.

A digest must occur exactly once for a successful lookup. Repeated matches are ambiguous and fail closed.

## Error behavior

Verification and lookup return null on invalid input. Normalization returns the empty string. Creation and direct conversions report stable domain errors. Errors must never include a submitted value, seed, URI or digest. Web Crypto performs the cryptographic operations. Fixed-length comparisons avoid early exits but make no runtime-level timing guarantee.
