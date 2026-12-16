# Redaction

The [portable records](vectors/records.json) cover headers, nested fields, overlapping literals and text that must stay unchanged. Values are synthetic.

Header matching ignores ASCII case. Preserve the caller's spelling. Replace sensitive values, including arrays, with `[REDACTED]`. Also mask accessor properties. Body filtering masks fields containing secret, key, token or password, plus the names in the exported list. Stop at repeated references, accessors, non-data objects and objects at depth 64. Use literal replacement on known values before logging free text. Cover the union of overlapping matches, and replace adjacent matches separately.

For text scanning apply NFKC normalization and remove Unicode format characters. Match locations are UTF-16 offsets in that normalized text. Return a fixed ellipsis as the sample. Preserve the original characters when redacting ordinary content. Use normalized output when only the normalized form matches. If both forms match but the resulting masks disagree after normalization, replace the entire input once. An unmatched private key opening masks through the next opening or the end of the input. Mask each recognized span with `[redacted secret]`. Recognition includes common service tokens, bearer values and private key delimiters.

The request recorder replaces share tokens, session parameters and matching credentials with `[redacted]`. Diagnostic filtering also covers URL user information, partially masked keys, authorization schemes and long opaque values. Report filters apply this to error strings, warnings and log messages, leaving unrelated fields to the host.
