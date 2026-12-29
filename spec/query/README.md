# Query protocol

`vectors/queries.json` supplies the schema and ordinary request cases. `vectors/validation.json` uses that same schema for stricter validation and date ordering. For each request, compare the serialized query and row offset or the first error code. Omit absent properties and preserve list order. Preserve object entry order when compiling conditions, including the operators on one field.

`vectors/extended.json` adds 926 requests with the same schema. The matrix includes the declared field kinds against all operators, unknown operators, nested groups, typed ordering, path masks and date boundaries. Compare each input and expected result in both runtimes.

## Request

- Read sort keys before filters, then page, fields, expansion and search. Accept signed comma-separated keys, indexed tokens or structured field and direction pairs. At most three keys may be used. The declared default applies when the request has no keys. The explicit legacy order converter drops unknown keys and truncates to three.
- Filters use equality for a scalar, membership for a list, or an object of operators. Ignore null properties. Use `isNull` for null tests. Limit paths and group depth to two, groups to 20 members, objects to 32 active keys and membership lists to 200 values. Adapters distributing boolean trees must cap generated conjunctions at 256. Bind only typed values.
- Preserve exact decimal strings. Accept safe integer numbers for decimals. Read numeric strings in base ten. Accept calendar dates as UTC midnight or ISO timestamps with an explicit zone and up to three fractional digits. Compare date bounds by instant and preserve the original wire strings.
- Pages are one-based with a maximum of 1,000. The default size is 20 and the maximum is 100. A resource can lower the ceiling. Accept only whole safe integers or integer strings. Use one cursor direction with a declared default sort and no page number. Check cursors against the effective order using the [pagination contract](../pagination/README.md). Cursors skip zero offset rows.
- Accept up to 60 field paths of two segments and five expansions of three segments. Deduplicate after applying limits. Selecting a parent includes the entire authorized parent, regardless of child order. Project own keys only. Keep the order and null entries of to-many relationships. No selection returns the input unchanged.
- Limit trimmed search text to 128 UTF-16 units. The raw query string cap is 8,192 UTF-8 bytes.

## Offset connections

Use [the connection vectors](vectors/connections.json) for positional lists. A cursor holds the canonical decimal spelling of a zero-based integer from 0 to 9007199254740991, encoded as standard Base64 with required padding. Zero is `MA==`. Reject leading zeroes, signs, whitespace, unsafe integers, noncanonical padding and alternate bit patterns with `PAGINATION_CURSOR_INVALID`. A position is valid only for the same stable ordering and scope. Apply authorization on every read.

Resolve the window before querying. Null arguments count as absent. Validation proceeds in this order.

1. Refuse both sizes (`first` and `last`) or both anchors (`after` and `before`) with `PAGINATION_DIRECTION_CONFLICT`.
2. Require `before` for `last`, otherwise return `PAGINATION_ANCHOR_REQUIRED`.
3. Refuse cursor parameters combined with `limit` or `offset` with `PAGINATION_STYLE_CONFLICT`.
4. Read the size from `first`, `last` or `limit`. Truncate a finite number toward zero. Zero or absence gives 20. Clamp other values to 1 through 100. Truncate an offset and floor it at zero. Invalid numeric inputs raise `VALIDATION_FAILED`.
5. Start just after an `after` position. A `before` window ends just before the anchor, in display order. Reduce the width if it would otherwise reach past the start. Before row zero the result is empty. The host must skip the fetch when the returned width is zero.
6. Refuse starts beyond 1,000 times the requested width after clamping, including starts derived from cursors. The code is `QUERY_PAGE_LIMIT_EXCEEDED`.

Supply an already sliced list, its authorized total, the start and the resolved width. The default total and default width are the number of returned rows. The start defaults to zero. Counts and positions must be nonnegative safe integers. Preserve row order and label every edge with its absolute position. An empty slice has null boundary cursors. There is a previous page when the start is positive. There is a next page when rows remain and either the slice is empty or the next start fits the depth bound. An empty slice has no cursor to follow.

## Extensions

Declared paths take precedence over a scoped resolver. A dynamic key begins with an ASCII letter followed by letters, digits or underscores, up to 64 characters. Filtering and sorting require independent grants. Carry the prefix, resource and key into translation. Reject a missing resolver during translation. Bind tenant and row visibility separately.
