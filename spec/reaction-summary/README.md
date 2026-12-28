# Reaction summary

A reader supplies an ordered list of visible record IDs and a list of reaction rows from one scope. The host chooses the scope, resolves identities and projects times to integer milliseconds. The summary uses no clock and does no profile lookups.

1. Match IDs and emoji as exact strings. A row outside the requested records or with a null or empty actor ID or emoji contributes nothing. Omit empty groups. Records appear in the requested order. If a record ID repeats, its last position determines its order.
2. Within each record, process known times from earliest to latest, including zero and negative times. Unknown times (`null`) follow all known times. Ties keep original input order. The first contributing row for an emoji determines the position of that group.
3. For each distinct pair of record and emoji, keep the first row for each actor. Return zero-based indexes into the original input in reaction order. The length of that list is the count. The viewer index is the retained input index for the viewer, or null if absent. A missing, null or empty viewer ID matches nobody.
4. Record IDs are strings. Actor IDs and emoji are strings or null. Times are null or integers from -9007199254740991 through 9007199254740991. Validate all rows, including those outside the requested set. Reject malformed input with `REACTION_INPUT_INVALID`.

Example: two identical reactions from one actor at times 30 and 10 select the second row, even when its host reaction ID is missing. The host still knows that the viewer reacted from the selected index. It supplies any reaction ID, record type or display details separately.

[Shared cases](vectors/summary.json) cover reader order, deduplication, ties, unseen actors, opaque keys and time limits.
