# Tax basis and rounded parts

Apply a resolved list of tax parts to one net amount. The caller chooses the rates, establishes their order, sorts parts within each rate and omits non-posting entries. This calculation has no knowledge of geography, exemptions, dates or document ownership. Inclusive prices require a separate net extraction step.

## Derive a basis

`calculationBasisOf(amountType, isCompound)` gives the basis for stored flags. Missing or null values default to a percentage and no compounding. A fixed amount always applies per unit. Reject unrecognized values. For a partial update, combine each changed flag with the stored value of the other before calling this function. Leave the stored basis untouched when neither flag changes.

| Amount type | Compound | Basis |
| --- | --- | --- |
| PERCENT | false | NET |
| PERCENT | true | RUNNING_TOTAL |
| FIXED | false | PER_UNIT |
| FIXED | true | PER_UNIT |

## Assess one line

`assessTaxParts` accepts a three-letter uppercase currency, its integer decimal scale from 0 through 6, an already rounded net, quantity and an array of parts. Inputs use decimal strings with an optional minus sign, one to fourteen integer digits and up to six fractional digits. No exponents or whitespace. The arithmetic accepts signed adjustments. Validation of permitted rates and quantities belongs to the caller.

1. Start the running amount at net. Visit every part once in input order. Recompute the base even within a single rate.
2. Multiply net by `baseFactor` for a simple part. For a compound part use the running amount instead of net. Round that result to the currency scale and report it as `baseAmount` for either amount type.
3. For a percentage, multiply the rounded base by the fractional rate. For example, 5% uses `"0.05"`. For a fixed part, multiply the specified per-unit amount by quantity. Its currency must match. A compound flag changes the reported fixed base but the charge still depends on quantity.
4. Multiply by the signed `factorPercent` divided by 100. Use the money library's twelve-place working precision after each multiplication. Round the charge to the currency scale, with ties away from zero. Add this rounded charge to both the tax total and the running amount.
5. Return the ordered basis, base and amount for each part, plus their summed tax. Monetary results carry six decimal places. An empty chain returns zero. Retain zero-value parts.

## Balance exact tax shares

Use `balanceTaxShares(roundedTotal, shares)` or `balance_tax_shares` when a document total is rounded once. The host chooses how to round the combined amount. Supply that result and the exact signed share of each line in the same minor unit. Preserve the order of the lines.

All integers are decimal strings. Use `0` or digits with no leading zero, with a minus sign only for negative values. Each share has a signed `numerator`, a positive `denominator` and an optional `room`. Room is the nonnegative number of **additional** units the line can take. Omitted or null room is unlimited. Invalid integers or ranges raise `TAX_INVALID_INPUT`.

1. Truncate each share toward zero. Subtract the sum of those whole units from the requested total.
2. Only shares with the sign of this difference may absorb it. A zero share never changes. A whole share with that sign can still receive a unit.
3. Rank eligible lines by decreasing absolute fractional remainder. Compare fractions exactly. Break ties by decreasing absolute share, then by earlier input position.
4. In that order, give one unit of the required sign to each line that still has room. Repeat in the same order until the total is met or no line can take another unit.
5. Return the resulting integer strings in `parts`, in input order. Return the signed gap in `unassigned`. It includes the full requested amount if there are no lines. The parts plus this gap must equal the requested total.

The host decides how to handle a nonzero gap before posting. Keep line-by-line rounding and lump-sum allocation separate. See [the balance vectors](vectors/balance.json).

## Failure behavior

Invalid shape, flags, scale and decimal syntax raise `TAX_INVALID_INPUT`. A net containing a fraction of a minor unit raises `TAX_UNROUNDED_NET`. A different fixed currency raises `TAX_CURRENCY_MISMATCH`. Money overflow and representation errors retain their money codes. A failed calculation never returns a partial result.

See the [shared vectors](vectors/parts.json) for examples of a split compound rate, fixed charges and rounding boundaries.
