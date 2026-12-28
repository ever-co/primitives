# Pagination

Opaque positions use UTF-8 encoded as canonical unpadded base64url. Preserve a leading byte order mark as data. Reject invalid UTF-8, invalid trailing bits and payloads over 512 encoded characters. Every reader validates its own format. Cursors carry no authority. The caller must enforce tenant and access scope on every query.

## Sorted rows

Emit the sort value and nonempty row ID separated by `|`. Replace each percent sign with `%25` and each separator with `%7C` in each field, in that order. A missing sort value uses the empty string, preserving the existing ambiguity with an empty value. Dates use their UTC ISO representation.

When the caller supplies an order, append a third field with an eight-digit lowercase hexadecimal fingerprint. Join field names with commas and prefix descending keys with a minus sign. Hash the resulting UTF-16 code units in order with FNV-1a, starting at 2166136261 and multiplying by 16777619 modulo 2³² after each XOR. An explicit empty order is `00000000`. Without an order omit the field. A different supplied fingerprint raises `QUERY_CURSOR_SORT_MISMATCH`. A historical two-field position is readable under either order. The fingerprint detects mistakes and provides no authentication.

## Timestamp and ID

Use the compact JSON object `{"v":1,"u":"2026-03-01 10:15:00.001001","i":"6b1e0f2a-0000-4000-8000-000000000000"}` in this exact property order. Retain the database timestamp as fixed-width calendar text with zero to six fractional digits. Keep the ID's original case and require the hexadecimal 8-4-4-4-12 layout. Reject impossible dates, altered versions, extra fields and noncanonical JSON. Database comparisons must use stored precision and the ID as a tie-break.

Year 0001 and the all-zero ID form a valid position. Year 0000 is invalid. The codec assigns no special meaning to a starting position. Preserve trailing zeros in fractional seconds exactly, including when two representations describe the same instant. Reject duplicate keys, reordered keys and extra whitespace even if parsing would yield the same values.

Truncate a finite numeric limit toward zero and clamp it to 1 through 500. Missing and non-finite limits use 200. The host owns filtering, ordering, database access and the decision to request one extra row.

Both readers raise `QUERY_CURSOR_INVALID` on malformed cursors. Invalid inputs to an encoder raise `VALIDATION_FAILED`. Encoders must never emit a token that their reader cannot consume. Do not copy malformed tokens or row contents into an error.

The [vectors](vectors/pagination.json) fix the exact bytes, successful round trips, refusal codes and limit behavior. They contain synthetic values only.
