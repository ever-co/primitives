# Coupon eligibility

Check an already scoped coupon at one supplied instant. No codes or customer identifiers cross this boundary. Only `ELIGIBLE` is a positive answer. This is a read decision. A writer must enforce its own limits when redeeming.

The caller supplies a matching coupon or null, an instant in integer epoch milliseconds and one of three customer states. Pass `anonymous` when no customer is present, `pending` before reading a present customer's usage, or the number of counted uses for that customer. The host chooses which ledger entries count and isolates them to the coupon and customer in the current scope.

Map the link and activation state to booleans. Supply the total use count. The start, end and both limits can be absent or null. Use safe integers, with instants in the range from −8640000000000000 to 8640000000000000 inclusive and counts and limits from 0 to 9007199254740991 inclusive. Malformed input produces `COUPON_ELIGIBILITY_INVALID_INPUT` before evaluation. Convert date values in the host and reject unreadable dates there.

Apply the first matching rule.

| Condition | Result |
| --- | --- |
| Missing coupon | COUPON_INVALID |
| No promotion link | COUPON_NOT_LINKED |
| Inactive | COUPON_INACTIVE |
| Before the start or at or after the end | COUPON_EXPIRED |
| A total limit is set and usage has reached or exceeded it | COUPON_LIMIT_EXCEEDED |
| No customer, or no positive per-customer limit | ELIGIBLE |
| Customer usage is pending | NEEDS_CUSTOMER_COUNT |
| The customer's count has reached or exceeded the limit | COUPON_CUSTOMER_LIMIT_EXCEEDED |
| Otherwise | ELIGIBLE |

A zero total limit blocks every use. A zero per-customer limit skips the customer check. An empty or reversed window contains no instant. On `NEEDS_CUSTOMER_COUNT`, read the scoped count once and call again with the same terms and instant. A failed read must never become a count of zero.
