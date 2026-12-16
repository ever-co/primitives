# Timestamped webhook signatures

Sign the canonical ASCII timestamp, a single period and the unchanged payload bytes with HMAC-SHA256. A timestamp is zero or one to fifteen decimal digits without leading zeros. Time is Unix seconds. Text values use UTF-8 without normalization. Keys must be nonempty.

Emit `t=<seconds>` and one `v1=<64 lowercase hex characters>` per key, joined with commas in caller order. Split received headers on commas and trim surrounding whitespace on each part. Use the first exact `t=` and every exact `v1=`. Ignore unknown fields. Skip malformed signatures. Verify the digest bytes regardless of hexadecimal case.

The receiver supplies its own time and tolerance as nonnegative safe integers. The default tolerance is 300 seconds. Reject if the absolute difference exceeds the tolerance, the timestamp is absent or noncanonical, or no digest verifies. Check every valid candidate using a cryptographic verification function.

[Examples](vectors/deliveries.json) include zero and maximum timestamps, rotation, multiline and Unicode payloads, and both window edges. All keys are synthetic.
