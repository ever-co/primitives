# Cart totals

Start with priced lines and shipping methods in one currency. The caller determines eligibility, allocations, currency, taxes and payment state. All amounts and quantities are plain signed decimal strings with one to fourteen integer digits and up to twelve fractional digits. Exponents, whitespace and a leading plus are invalid. The currency is three uppercase ASCII letters. Set currencyDecimals to an integer from zero through six. Results have six fractional digits and fit fourteen integer digits.

## What to add

1. Give each line a distinct nonempty ID. Shipping methods also have distinct nonempty IDs in their own namespace. Multiply price and quantity at the twelve-place money working scale, then round the product to currency precision. Round each shipping charge separately. Ties go away from zero at each boundary.
2. Remove each inclusive owner's supplied tax from its rounded charge. Add all item tax rows to itemTaxTotal and all shipping tax rows to shippingTaxTotal. Even a tax with no matching owner contributes to its category total. Supply only rows for this document.
3. Classify each adjustment by the sign of amount. Use the magnitude of netAmount when supplied, otherwise the magnitude of amount. A positive row adds a fee to the subtotal, a negative row adds a discount and zero has no effect. Count only line adjustments whose owner exists. Document adjustments contribute once to the item side. Include every shipping adjustment once, even a document-wide one. Never send both an allocation and its parent.
4. Calculate discountTotal as the sum of both discounts. taxTotal equals itemTaxTotal. Compute grandTotal by adding itemSubtotal, shippingSubtotal, taxTotal and shippingTaxTotal and subtracting discountTotal.
5. The presence of either creditLines or transactions, even empty, adds all four balance fields. Sum the signed credits. Count positive CAPTURE, CREDIT and MANUAL payments. Count the magnitude of negative REFUND, CHARGEBACK, VOID and MANUAL payments as refunds. Ignore every other direction and type. Include a void only for a reversed capture. Subtract credits and payments from the grand total and add refunds. A negative balance indicates overpayment.

## Reconciliation

Accumulate ledger entries exactly at twelve places. Round each aggregate separately to currency precision, including the grand total and any balance. Require the posted amounts to satisfy all three equations in step 4 and the balance equation in step 5. Rounding can break an equation, especially with sub-minor ledger entries. Refuse that snapshot. A balanced snapshot alone cannot establish that the ledger was complete, that each original row was already posted at currency precision or that a refund was authorized.

Use TOTALS_INVALID_INPUT for invalid data or duplicate IDs. Use TOTALS_NOT_SETTLED for an inconsistent snapshot, a partial balance, negative discount, payment or refund magnitudes or posted digits below currency precision. Use MONEY_AMOUNT_OVERFLOW for values outside the storage range. The host owns any conversion to numeric database columns and must check for precision loss.

See the [shared cases](vectors/totals.json).
