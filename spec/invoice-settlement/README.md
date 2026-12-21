# Invoice settlement

Both entry points require a three-letter uppercase ASCII currency code and its historical currencyDecimals, an integer from 0 to 12. All amounts use decimal strings with an optional leading minus sign, 1 to 14 integer digits and optionally a decimal point followed by 1 to 12 digits. Results use canonical decimal text without padding or negative zero.

## Balances

1. Round the signed invoice total once to the specified precision. Use the nearest minor unit with ties away from zero.
2. Validate every posting. Add only postings in the invoice currency, at full precision. A refund reduces the sum. Duplicate entries count twice. The caller must enforce ledger identity.
3. Compute the difference between the rounded total and net paid. Return the positive part as amountDue and the magnitude of the negative part as credit. The state is OPEN for a positive difference, SETTLED for zero and OVERPAID for a negative difference.
4. Return currency, roundedTotal, netPaid, amountDue, credit and state. Refuse an out-of-range rounded total, final net sum or balance with MONEY_AMOUNT_OVERFLOW. Intermediate sums are unbounded so the order of the postings cannot affect the result.

## Incoming payments

Return the canonical amount only if the currency agrees, the amount is positive and the value is exactly representable in minor units. Otherwise return null. An amount above the remaining debt is allowed. The host decides whether to accept it.

Malformed required fields fail with INVOICE_INVALID_INPUT. Validate before filtering other currencies. Ignore unrelated fields. Never infer missing precision from a mutable currency table. The [vectors](vectors/settlement.json) apply to both runtimes.
