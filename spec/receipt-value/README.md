# Value of a partial receipt

One source has a fixed quantity and a posted value. A host accepts that quantity in one or more receipts. Each receipt takes the difference between two cumulative amounts. For one unit of value split into three equal receipts with two decimal places, the boundaries are 0.00, 0.33, 0.67 and 1.00. The middle receipt takes 0.34.

The input has five required fields. All amounts and quantities are nonnegative strings of 1 to 14 ASCII integer digits without redundant leading zeroes, optionally followed by a point and 1 to 6 digits. Reject signs, whitespace, exponents and extra digits. Ignore unrelated fields.

- `decimals` is an integer from 0 to 6. It gives the number of fractional digits in the output.
- `value` is the posted amount for the whole source. Digits beyond `decimals` must be zero.
- `quantity` is the original positive quantity.
- `receivedBefore` counts all previously accepted units.
- `received` is the positive increment on this receipt.

Reject malformed fields and zero quantities for the source or increment with `RECEIPT_VALUE_INVALID_INPUT`. Then reject `receivedBefore + received > quantity` with `RECEIPT_VALUE_EXCEEDED`.

Express the source value as integer posting units V. At cumulative count C, round V × C / quantity to the nearest integer, taking the larger integer on ties. Use exact quantities throughout. Subtract the result at the previous count from the result at the new count. Format the difference as a decimal string in major units with exactly `decimals` fractional digits. At zero places, omit the point.

Adjacent receipts cancel their shared boundary. Splitting or joining consecutive receipts preserves the amount for that interval. A positive receipt can carry zero value. A completed series always accounts for the posted amount in full.

The host selects the source, currency and receipt order, and atomically records the new cumulative quantity and value. It must handle retries and concurrent receipts. The calculation does no stock movement or posting.

See the [shared examples](vectors/receipts.json).
