# Recurring charge proration

A change during one billing period replaces one recurring amount with another. The host chooses the actual period, currency and posting precision. Calendar rules, time zones, discounts, eligibility and payment remain with the host.

Give the calculator both recurring amounts and two signed counts of whole milliseconds. The period must be positive. Remaining time is the end instant minus the change instant. Both counts must be within the inclusive range from −9,007,199,254,740,991 to 9,007,199,254,740,991. Earlier changes use the whole period and changes at or beyond the end use zero.

Amounts are signed decimal strings with an optional leading minus, 1 to 14 ASCII integer digits and optionally a point followed by 1 to 12 digits. No spaces, exponent or separators. Currency is three uppercase ASCII letters. The supplied posting precision is an integer from zero through six. The calculator always validates both amounts.

1. Clamp remaining time to the period. Divide by the period and truncate to twelve decimal places.
2. Multiply each amount by that share. Round each product half up at twelve places and then half up at posting precision. Ties go away from zero.
3. Credit the previous amount and charge the new amount. Subtract the posted credit from the posted charge to get the signed net. A negative net means a credit is due.
4. Return the share with twelve places and all three amounts with six places. Never emit negative zero.

For half a period on a change from 0.01 to 0.02 with two posting places, both sides post 0.01 and the net is zero. Rounding the change alone would overcharge by 0.01.

Malformed records fail at decoding or validation. A field outside its domain returns `PRORATION_INVALID_INPUT`. A carry or net that exceeds fourteen integer digits returns `MONEY_AMOUNT_OVERFLOW`. Extra host metadata is ignored. The [vectors](vectors/changes.json) are shared by all implementations.
