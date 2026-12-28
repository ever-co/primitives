# Outbox partition heads

An outbox can contain several events from the same partition. The first unfinished event holds its place during a retry delay or a lease. Only its completion or removal from the unfinished set lets the next event take that place.

## Host contract

Supply a snapshot of unfinished candidates in the order to consider them. Within a partition the oldest unfinished event must appear first. Include leased and delayed heads. Filtering by time, skipping locks or starting partway through a partition before selection can expose a successor too early. If a scan ends early, the result covers only the supplied rows.

The host applies tenant and subscriber scope and supplies the effective partition key for each row. Use a stable key for an unpartitioned entry. Keep unrelated streams distinct. Keys are exact strings, including whitespace and case. This operation never interprets or normalizes a key.

## Selection

Return zero-based input positions in encounter order, up to the requested limit. Examine only the first occurrence of each partition for eligibility. Its `availableAtMs` must be at or before `nowMs`. An explicit null means the Unix epoch. A held head consumes no capacity but still bars its successors. A zero limit returns no positions.

Validate the whole snapshot, including entries after capacity is reached. First check the limit, then the clock, then the rows in order. The limit must be a nonnegative safe integer (`OUTBOX_LIMIT_INVALID`). Times are integer milliseconds from the Unix epoch within ±9007199254740991 (`OUTBOX_TIME_INVALID`). A missing collection, row or string key is an input shape error (`OUTBOX_CANDIDATE_INVALID`).

The [shared examples](vectors/selection.json) cover ordering, readiness, limits and numeric boundaries. Typed callers supply the specified row shape. The host still owns locks, durable leases, attempt counts and delivery. Keep the snapshot stable while applying positions under the same transaction.
