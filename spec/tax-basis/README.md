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

## Failure behavior

Invalid shape, flags, scale and decimal syntax raise `TAX_INVALID_INPUT`. A net containing a fraction of a minor unit raises `TAX_UNROUNDED_NET`. A different fixed currency raises `TAX_CURRENCY_MISMATCH`. Money overflow and representation errors retain their money codes. A failed calculation never returns a partial result.

See the [shared vectors](vectors/parts.json) for examples of a split compound rate, fixed charges and rounding boundaries.
