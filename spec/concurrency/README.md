# Optimistic concurrency

The [portable examples](vectors/versions.json) distinguish an absent version, malformed input, a stale write and a missing record. Revisions are positive integers through 9007199254740991. Stored values accept decimal digits. The compatibility header parser also accepts quoted decimal tags and the weak prefix. Use the first value of a repeated header. A comma-separated list preserves first-seen order and rejects the whole list if any member is invalid. The wildcard must stand alone.

Reads skip preconditions. On a write, an absent required header requests a precondition. A malformed header takes precedence over a missing record. Given a known version, retain only the matching version or report a conflict. For a deferred read, keep all client choices. Zero in a wildcard preflight means the write still needs an actual revision.

A single version needs no preliminary read. For several versions use the observed one only when the caller accepted it. Otherwise retain the first requested version, which keeps the update conditional. An empty list or an unreadable row supplies no predicate. Snapshot the choices before awaiting the reader. A reader exception propagates.

The host applies a single conditional update scoped by row identity, tenant and accepted version. Increment after checking the safe integer bound. A positive affected count reports success. Zero means missing only when absence is known, otherwise report a conflict with the current version if available.
