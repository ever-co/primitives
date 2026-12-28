# Dead letter decisions

A dead letter stores a failed job. A decision marks a new failure as replayed or discarded. Both outcomes are final. The [shared cases](vectors/decisions.json) specify the snapshots, requests, write plans and errors.

## Inputs

* The snapshot contains a status and a boolean `hasPayload`. Only `NEW` accepts a decision. For replay, the original payload must be present. Null and absent mean missing. False, zero and an empty string count as present. Keep the payload outside the planner.
* Use a whole number of milliseconds from the Unix epoch, in the inclusive range −9007199254740991 to 9007199254740991. The caller supplies the instant.
* Resolve actor and job identifiers before planning. Omit an absent identifier. An explicit one must be nonempty and have no leading or trailing ECMAScript whitespace. Preserve identifiers in full.
* A discard needs a nonblank reason and a positive safe integer limit in UTF-16 code units. Trim using ECMAScript string trim rules, including U+FEFF and excluding U+0085. Keep the first units up to the limit. Do not trim again. A cut through a surrogate pair is an error. Combining sequences can be shortened. No normalization is applied.

## Plan

A replay expects `NEW` and a present payload. Write `REPLAYED`, the replay instant and any replay actor. A fresh job ID goes only in the metadata patch under `replayedJobId`. A discard expects `NEW` and writes `DISCARDED`, the discard instant and the bounded reason. The optional discard actor goes in the metadata patch under `discardedByUserId`. An empty patch leaves metadata unchanged.

The writer supplies the row identity and scope. Check the expected conditions, apply the changes and merge the patch in one guarded operation. Require exactly one affected row. Preserve all unrelated metadata and the original job identity. The caller owns authorization, storage constraints, queue submission and reconciliation. The plan does not reserve a job or prove a delivery.

## Refusals

Check the snapshot, operation and required payload first. Reject invalid state, an unknown operation, absent replay input or a blank reason with `JOB_DEAD_LETTER_STATE_INVALID`. Reject an invalid instant with `JOB_DEAD_LETTER_TIME_INVALID`. After the instant, check the actor and the operation's fields. A malformed identifier, invalid Unicode, invalid reason type, invalid limit or split character raises `JOB_DEAD_LETTER_TEXT_INVALID`.
