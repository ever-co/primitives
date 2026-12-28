# Job attempt completion

Each row describes one attempt. A caller supplies the current state, a positive attempt count and the start time in integer milliseconds. Use null for an unknown start. The caller supplies all times and chooses a positive stale window in integer milliseconds. Counts, timestamps and results must be safe integers. Times may precede the epoch.

- Only a running attempt may end. A finish accepts success, failure, cancellation, an overlap skip or a pause skip. Retain the stored count if omitted and reject any decrease.
- Use the whole milliseconds of a stated nonnegative finite duration. Otherwise derive elapsed time from the two timestamps. A missing start or a backwards clock gives zero elapsed time.
- A reclaim returns null for an unknown start or an age at or below the window. One millisecond past that window it plans cancellation, preserving the original count. Never round a long duration to fit a database column.
- Check the snapshot before evaluating the request. Reject a closed or unknown state with `JOB_EXECUTION_STATE_INVALID`. This also covers invalid outcomes, counts and operation kinds. Invalid instants, invalid windows and unsafe duration results raise `JOB_EXECUTION_TIME_INVALID`.

A plan supplies an expected snapshot and the new values. The writer must also scope by the immutable row identity and require exactly one affected row. Compare a null start using the database's null predicate. If the record changed, do not report the outcome or open a replacement on the strength of the stale plan. The caller handles storage limits, error details and any external work.

[Portable cases](vectors/attempts.json) include conflicting completions, strict timeout boundaries, count changes, backwards clocks and durations on either side of the signed 32-bit limit.
