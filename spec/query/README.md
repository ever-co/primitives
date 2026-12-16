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

## Extensions

Declared paths take precedence over a scoped resolver. A dynamic key begins with an ASCII letter followed by letters, digits or underscores, up to 64 characters. Filtering and sorting require independent grants. Carry the prefix, resource and key into translation. Reject a missing resolver during translation. Bind tenant and row visibility separately.
