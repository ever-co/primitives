# Payment collections

A snapshot describes one collection in a single currency. Supply a positive target amount, the
cumulative authorized, captured, refunded and canceled amounts, and the previous collection status.
Use three uppercase ASCII letters for the currency. Use nonnegative exact decimal strings with one
to fourteen integer digits and up to twelve fractional digits. Signed zero counts as zero.
Whitespace, exponents, binary floating point inputs and implicit rounding are unsupported.
A movement adds a nonnegative amount in that same currency. Zero is allowed, including an attempt
that releases nothing.

## Reading the snapshot

Apply the first matching rule.

1. With positive capture, the status is `COMPLETED` when capture reaches the target less cancellations.
   Otherwise it is `PARTIALLY_CAPTURED`. Refunds never reduce the gross capture.
2. With no capture, cancellation reaching the target gives `CANCELED`.
3. With positive authorization, reaching the original target gives `AUTHORIZED`.
   A smaller authorization gives `PARTIALLY_AUTHORIZED`.
4. Keep an existing `AWAITING` or `FAILED` hint. Otherwise return `NOT_PAID`.

Any positive counter counts as activity, even if a later refund or cancellation offset the movement.

## Planning one change

Check the new cumulative amount against its ceiling. Equality is allowed.
Return only the updated counter in canonical decimal form and the newly derived status.

| Kind | Counter | Ceiling | Error on excess |
|---|---|---|---|
| AUTHORIZE | authorizedAmount | target | PAYMENT_AMOUNT_EXCEEDS_AUTHORIZED |
| CAPTURE | capturedAmount | target | PAYMENT_OVER_CAPTURE |
| REFUND | refundedAmount | gross capture | REFUND_AMOUNT_EXCEEDS_CAPTURED |
| CANCEL | canceledAmount | authorization less gross capture | PAYMENT_CANCEL_EXCEEDS_AUTHORIZED |

The change object contains only `kind` and `amount` for movements. Session hints have only `kind`.
An `AWAIT` or `FAIL` hint yields the status alone, respectively `AWAITING` or `FAILED`.
Ignore either hint after any activity by returning null.

Malformed inputs yield `PAYMENT_COLLECTION_INVALID_INPUT`. A Rust caller must first decode the typed
shape. Check remaining capacity before adding. This preserves the movement-specific refusal even
when the proposed cumulative amount would exceed fourteen integer digits.
The caller must validate the individual payment, provider state and permitted operation. These
calculations check the aggregate ceilings independently and assume a consistent host snapshot.
They never initiate a payment, perform a write, choose a timestamp or retry a request.

The [shared examples](vectors/collection.json) overlay each snapshot on the base object.
Invalid rows supply their own overrides. Each successful patch applies to that snapshot only.
