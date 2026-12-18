# Exact money contract

Division carries the distinction between an exact result, a tie and a nonzero tail. At zero places, one divided by 100000 must yield one with UP and fail with ROUNDING_REQUIRED with NONE. With HALF_EVEN, 0.50001 rounds to one and 0.5 rounds to zero. The low-level decimal division helper still truncates toward zero.

A monetary amount has a decimal string, currency code and a stored number of decimal places. Preserve the precision of an existing amount when an application changes a currency setting. Accept up to fourteen integer and twelve fractional digits at the money boundary. Reject exponential notation and nonfinite numbers. Use decimal strings for API amounts.

Arithmetic works on signed integers and powers of ten. No implicit currency exchange or storage rounding. At an explicit boundary choose half up, half even, away from zero, toward zero or reject inexact input. Dividing five by seven at twelve places yields 0.714285714286. One cent split across three equal weights goes to the first share. For equal fractional remainders rank higher weights first, then original input position. Allocate the absolute value and restore its sign, preserving the total even on refunds.

Quantising to an increment decides the step count from the exact remainder of the amount and the increment, never from a quotient truncated at a guard scale: one cent against an increment of `1000000000000` is one whole step with UP, HALF_UP and HALF_EVEN, is refused with `ROUNDING_REQUIRED` with NONE, and is nothing at all with DOWN. An increment carries no meaning in its sign; only its distance from zero does. The reported difference is `rounded - amount`, and adding it back to the amount reproduces the rounded value exactly.

Wire vectors use decimal strings for arbitrary-size integers and JSON numbers for scales and comparison results. An object holding units and scale has a signed integer string in `units`. Decode the first argument of `formatDecimalUnits` as a signed integer. Unit totals must agree exactly. Do not compare monetary values using a floating-point tolerance.

Addition and subtraction of decimal strings preserve the wider operand scale, even when the fractional digits cancel. For example, subtracting `0.000001` from `1.000001` yields `1.000000`. Use the normalization function for a minimal representation.

Each failure has a stable domain code. A host maps that code to its protocol. Currency and rounding settings are process-level startup configuration. Tests that customize settings must restore them before another case.
