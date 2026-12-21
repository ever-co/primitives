# Signed unit conversion

A factor states how many reference units one unit contains. Give the caller's signed quantity, the factors for its source and target units and the number of decimal places allowed in the target. For example, two cartons with a factor of 12 convert to 24 individual items with a factor of 1.

## Input and error order

The caller resolves both factors from the same unit family, including any item override or historical snapshot. Pass exact decimal strings. Use ASCII digits with a leading whole part and, optionally, a period followed by digits. Leading zeros count toward the digit limit. No whitespace, exponent or plus sign is accepted.

| Input | Requirement | Error |
| --- | --- | --- |
| Quantity | Optional minus sign, 1–14 integer digits and at most 12 fractional digits | `UNIT_INVALID_QUANTITY` |
| Source factor | Positive, 1–12 integer digits and at most 12 fractional digits | `UNIT_INVALID_SOURCE_FACTOR` |
| Target factor | Same limits as the source factor | `UNIT_INVALID_TARGET_FACTOR` |
| Target decimal places | Integer from 0 through 6 | `UNIT_INVALID_SCALE` |

## Arithmetic

Multiply by the source factor and divide by the target factor. An absolute quotient of 100000000000000 or greater before rounding raises `UNIT_CONVERSION_OVERFLOW`. Round once at the target scale, with ties away from zero. Never round the source value or either factor first.

Return a decimal string without leading or trailing fractional padding, with zero represented as `0`. Set `exceedsInputWidth` if rounding carried into a fifteenth integer digit. The caller must handle this value before storage or reuse as an input. Checking the destination column, stock limits and allowed sign remains the caller's responsibility.

Use factors of one to round in the same unit. The [examples](vectors/conversions.json) exercise both directions and boundary cases.
