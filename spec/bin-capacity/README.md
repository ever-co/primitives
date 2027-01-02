# Bin capacity

Compare one signed request with a bin's planning limit. Report an excess so the caller can warn the operator. The caller owns bin lookup, access, unit compatibility, stock movements and any decision to admit or reject a request.

## Order of evaluation

1. Normalize the requested quantity. A missing or null capacity gives `NOT_SET` with only the requested quantity.
2. Normalize the limit if present. If the bin has no declared unit, give `UNIT_UNDECLARED` with the request and capacity. Neither of these two outcomes uses the factor or implies a successful comparison.
3. Otherwise normalize the factor. It specifies how many units of capacity correspond to one requested unit. A missing or null factor means one. The host supplies the correct factor when the units differ.
4. Multiply the normalized request and factor. Round the product to six places. Subtract it from the normalized capacity. A negative remainder gives `EXCEEDED`, otherwise give `WITHIN`. Include both the converted value and the signed remainder.

## Numbers

Supply decimal strings with an optional leading minus, 1–14 ASCII integer digits and an optional period followed by 1–12 digits. Leading zeros count toward the width. Spaces, plus signs, exponents, empty parts and decimal numbers supplied as JSON numbers are invalid. Validate request, capacity and factor in that order. The corresponding codes are `BIN_INVALID_REQUEST`, `BIN_INVALID_CAPACITY` and `BIN_INVALID_FACTOR`. A declared capacity must have an explicit boolean indicating whether its unit is known.

Each normalization and the product round **half away from zero** to six places. For example, 2.0000004 first rounds to 2.000000, so a factor of two yields 4.000000. Multiplying before normalization would give 4.000001. Report each output as a decimal string with exactly six places, no leading zeros beyond the required integer digit and no negative zero. Preserve the full result even when a carry, product or difference exceeds the input width.

Signed requests can represent reversals. The arithmetic also preserves zero and negative limits or factors for historical measurements. Enforce any stricter unit and storage rules at the boundary before use. This check compares a quantity to a limit. It does not infer a unit, subtract existing occupancy or reserve space.

See the [shared cases](vectors/capacity.json).
