# Portable identifiers

A sortable ID encodes 48 bits of Unix time in milliseconds and 80 bits of supplied entropy. Treat both parts as unsigned, most significant byte first. Encode the time in ten characters with two leading zero bits and the entropy in sixteen. Use the alphabet `0123456789ABCDEFGHJKMNPQRSTVWXYZ`. Valid first digits range from 0 to 7. A nonempty prefix adds its literal value and one underscore before the 26 characters.

Validate in this order.

1. Reject nonintegral milliseconds or values outside 0 through 281474976710655 with `ID_TIMESTAMP_INVALID`.
2. Accept an empty prefix or 1 to 32 ASCII lowercase letters and digits starting with a letter. Reject other prefixes with `ID_PREFIX_INVALID`.
3. Require exactly ten octets for a sortable identifier or sixteen for a UUID. Reject other lengths or non-byte values with `ID_ENTROPY_INVALID`. Never alter the input buffer.

A UUIDv4 replaces the high nibble of byte 6 with 4 and the high two bits of byte 8 with binary 10. Offsets start at zero. Preserve all remaining bits. Use lowercase hexadecimal in groups of 8, 4, 4, 4 and 12 digits separated by single hyphens.

Predicates require the entire canonical string including the requested prefix, if any. They accept neither whitespace nor alternate spellings. A mismatched or invalid prefix returns false. Inputs outside native Rust types are tested at the TypeScript boundary. [Shared vectors](./vectors/ids.json) use a named operation and either an expected value or an error code. Both runtimes must consume every case.
