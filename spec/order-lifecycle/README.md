# Order lifecycle

An order has one status. A move requires an allowed pair and the guard for its destination. Check both using facts from the same authorized snapshot. Payment and fulfillment status are inputs. The host derives those from its ledger, verifies the actor, checks the revision again at write time and records the change.

| From | Possible next states, in order |
| --- | --- |
| DRAFT | DRAFT, PENDING, CANCELED |
| PENDING | CONFIRMED, REQUIRES_ACTION, CANCELED |
| REQUIRES_ACTION | PENDING, CONFIRMED, CANCELED |
| CONFIRMED | PROCESSING, REQUIRES_ACTION, COMPLETED, CANCELED |
| PROCESSING | REQUIRES_ACTION, COMPLETED, CANCELED |
| COMPLETED | ARCHIVED |
| CANCELED | ARCHIVED |
| ARCHIVED | None |

| To | Additional condition | Field to stamp |
| --- | --- | --- |
| PENDING | No capture | placedAt |
| CONFIRMED | No open approval and payment is NOT_PAID, AUTHORIZED or CAPTURED | None |
| COMPLETED | Settled | completedAt |
| CANCELED | No shipment and fulfillment is neither RETURNED nor PARTIALLY_RETURNED | canceledAt |
| ARCHIVED | Actor is STAFF or SYSTEM | None |
| All other destinations | None | None |

List successors without filtering. For valid inputs the predicate returns a boolean. Planning a denied move fails with `ORDER_STATUS_TRANSITION_INVALID`. A successful plan names the status and, when needed, the timestamp field. Only the caller supplies the time. Repeating a draft produces no timestamp.

Use exactly the status and actor spellings in the [vectors](vectors/moves.json). Validate every fact before evaluating the pair. TypeScript rejects unknown states, a missing context, unknown enum values and missing or non-boolean flags with `ORDER_INVALID_INPUT`. Typed callers must reject invalid values at decoding. Additional context fields have no effect.

The baseline permits every listed successor. Check every ordered pair against that baseline, including self transitions. For each guard tuple, overlay its third element on the baseline and compare the given pair with the fourth element. Check the timestamp selection on every success and the refusal code on every denial.
