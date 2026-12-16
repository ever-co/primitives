# Formula contract

## Input and result

A formula is at most 2,000 UTF-16 code units. Offsets are zero-based and end-exclusive. A schema describes a record of typed fields. A path reads only own fields and can project a column across rows. The checker returns the result type and distinct referenced paths in encounter order. Unknown fields, invalid calls and incompatible operands have positioned errors. Errors in branches that will never execute still matter at compile time.

## Evaluation

- From low to high precedence the operators are `or`, `and`, `not`, a single comparison, `&`, addition and subtraction, multiplication and division, and unary minus. Parentheses, function calls and prefixes nest at most 32 levels.
- Text uses double quotes. Escape quote, backslash, newline and tab with a backslash. Names start with an ASCII letter or underscore, then may include digits. Keywords and functions ignore ASCII case.
- Use canonical decimal strings for stored numbers and durations in seconds. Operations preserve up to 30 integer digits and 18 fractional digits. Round excess fractional digits half away from zero. Overflow and division by zero are errors. A percent literal divides its digits by 100.
- Dates describe calendar days from year 1 through 9999. Timestamps require an offset. Calendar parts of instants use UTC. Month addition clamps the day to the last available day. Supply a business date when calling `today()`. A missing date faults only when the function runs. An invalid date supplied in the options fails before evaluation.
- Missing or empty values generally propagate null. Aggregations skip null elements. `if`, `coalesce` and logical operators avoid unused work. A condition requires a true boolean. An empty value does not match.
- Each evaluation starts with 10,000 steps by default. Charge nodes, list work and text work in units of 1,000 characters. Text is limited to 65,536 UTF-16 code units. The host can share a budget across expressions and register trusted eager or lazy functions. An extension cannot replace a built-in.

## Form conditions

Compare all active rows in stable group and priority order. Require every row in one group. An empty set permits the operation. Record failures and unresolved paths even when another group succeeds. A date-time without an offset in a DATE condition denotes UTC. This convention is specific to form conditions. Preserve the same input as written for text comparisons. Reject unsafe patterns even under negation. Report each cached refusal once per listener, retaining at most 500 entries per listener and excluding oversized sources.

## Conformance

[The examples](vectors/examples.json) share one schema, record and date. Each case records either compile diagnostics or its checked kind, references and plain value or evaluation diagnostics. Diagnostic tuples are code, start, end and optional path.

For the syntax digest, preserve case order. Each entry is an array containing the tokens and the parsed tree, replacing a failed result with its first code and position. At every depth sort object keys lexicographically. Hash compact UTF-8 JSON with SHA-256. Key ordering is over ASCII field names. Keep the final END token and grouping spans.

## Operator matrix

Use [the matrix](vectors/matrix.json) with the example schema, record and date. Iterate the operands in order. For each left operand A emit every single function as `name(A)`. Then for each right operand B emit each infix expression `A op B`, each pair function `name(A, B)`, then `if(done, A, B)` and `if(unknown, A, B)`. Preserve the indicated spaces. The minus and not prefixes use the single function spelling. Collect the same result objects as in the examples in one array. Apply the same sorted compact JSON and SHA-256 convention to all 15,488 results.
