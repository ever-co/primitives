# Rule evaluation

A host supplies one owner's conditions and a plain context for that scope. Keep storage, ownership, authorization, diagnostics and resource limits in the host. A line-level condition receives one line's context. Callers decide how multiple lines combine.

## Write checks

The [scope matrix](vectors/scopes.json) lists allowed scopes by owner. The [operator matrix](vectors/operators.json) lists allowed operators by value type. Missing value types default to STRING. The [validation cases](vectors/validation.json) contain a candidate and the ordered codes to return. Diagnostics are for humans. Consumers should compare codes. A set has at most 20 groups and each group holds at most 50 rows. Validate all rows, including inactive ones, before persisting.

## Comparisons

Each [comparison row](vectors/comparisons.json) gives a condition, a context, a positive verdict and an optional failure category. Also run each row with negation. Negate only a successful comparison. An unresolved path or a failed conversion always returns false. Resolve dotted paths through own properties only. A present null differs from an absent path.

- STRING trims a scalar for equality. ENUM also uppercases it. Boolean values accept true, false, 1, 0 and their lower- or uppercase string forms. Prefix and suffix checks use the original strings.
- Supply exact decimals as plain strings. NUMBER and DECIMAL use decimal arithmetic. Numeric exponent notation fails decimal conversion. BETWEEN includes both endpoints. Lists ignore unconvertible entries and fail conversion when none remain.
- Dates accept epoch milliseconds, a calendar day in UTC or an ISO timestamp with an explicit offset or Z and up to three fractional digits. Local timestamps and invalid calendar days fail conversion. Keep portable data within the supported calendar and numeric ranges.
- IS_NULL recognizes a present null, an empty string or an empty array. CONTAINS checks a substring, a list member or an own value of an object.
- MATCHES is case-sensitive and checks a whole string. Apply the [pattern screen](../regex-safety/README.md) at write time and again before compiling stored text. Refuse subjects above 512 UTF-16 units. Cache at most 500 entries per evaluator and retain no oversized pattern keys. Refusals fail conversion.

## Groups and traces

[Group cases](vectors/groups.json) contain rules, context, optional inactive inclusion and the complete expected trace. Visit every active row in ascending group and priority order. Break ties by input order. Record the row ID when present, otherwise the attribute. A group succeeds when every member matches. A single successful group suffices. An empty active set succeeds. Preserve repeated entries in all trace lists.

## Cross-runtime replay

The [corpus](vectors/corpus.json) defines subjects, operands, patterns and a SHA-256 digest. Visit the operator matrix in file order. For each operator, iterate the value type's operands then all subjects. For membership and range checks use the current and next operand, wrapping at the end. Use the pattern list for MATCHES and one null operand for IS_NULL.

Encode each decision as one ASCII letter. Use M for a match, F for a mismatch, U for an unresolved attribute and C for a failed conversion. Hash the concatenation without separators or a final newline. Both runners must reproduce all 14,850 decisions. Recheck the counts and digest whenever the contract changes.
