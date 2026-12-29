# Order lifecycle

An order has one status. A move requires an allowed pair and the guard for its destination. Check both using facts from the same authorized snapshot. Payment and fulfillment status are inputs. The host supplies those from its ledger, verifies the actor, checks the revision again at write time and records the change.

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

## Deriving status from totals

The two classifiers are independent. Pass totals from a single authorized revision in one currency or a common quantity unit. The host chooses the transactions and lines, interprets their signs, expands legacy numeric values to plain decimal text and supplies session and failure flags. These functions classify the supplied aggregates. They do not validate the underlying ledger, determine settlement, grant a transition or persist a status.

Use the [status vectors](vectors/statuses.json). Overlay each input on its payment or fulfillment baseline. The result is a status from the existing transition vocabulary. Every named fact is required, even for a canceled order. Additional fields are ignored. Use a valid order status, boolean flags and decimal strings. The decimal kernel accepts surrounding whitespace, an optional sign, ASCII digits and an optional decimal point followed by 1 through 4096 digits. Aggregates may exceed one storage column. Never round them to decide equality. Numbers, exponent notation, blank values and malformed decimals are invalid. TypeScript reports `ORDER_INVALID_INPUT` with the field name. Rust rejects malformed shapes on decoding and returns the same code and field for invalid decimals.

### Payment

Subtract credits from the grand total to obtain the payable amount. Subtract voids from authorizations for the net authorization. Apply these rules in order.

1. A canceled order with zero capture is CANCELED.
2. With a positive capture, a refund at least as large is REFUNDED. A smaller positive refund is PARTIALLY_REFUNDED, even before full capture.
3. For a positive payable amount and a positive capture, meeting the payable amount gives CAPTURED. Less gives PARTIALLY_CAPTURED.
4. With zero capture, a positive payable amount and positive net authorization, meeting the payable amount gives AUTHORIZED. Less gives PARTIALLY_AUTHORIZED.
5. A failed attempt with zero capture and zero net authorization gives FAILED only in PENDING or REQUIRES_ACTION.
6. A pending session or one requiring more action gives AWAITING. Otherwise return NOT_PAID. A zero or negative payable amount alone cannot imply capture or authorization.

### Fulfillment

A canceled order is CANCELED. Otherwise subtract written-off and dismissed quantities from the ordered quantity. Keep the signed target.

1. A positive received return meeting a positive target gives RETURNED. Every other positive received return gives PARTIALLY_RETURNED.
2. A zero target or a fulfilled quantity meeting a positive target gives FULFILLED.
3. Otherwise a positive fulfilled quantity gives PARTIALLY_FULFILLED. Return NOT_FULFILLED in all other cases. A negative target stays distinct from zero.
