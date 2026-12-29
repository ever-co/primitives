# ever-query

Parse JSON requests into typed filters, sort keys, page requests and field selections shared across transports.

## Offset connections

Read only the authorized slice in stable order. Return an empty slice without issuing a row query when `take` is zero. Use the same scope for the count. The `base64` crate handles the padded standard alphabet for decimal positions.

```rust
use ever_query::{connection_from_offset_page, resolve_connection_window};
use serde_json::json;

# fn example() -> Result<(), ever_query::QueryError> {
let window = resolve_connection_window(&json!({"first":2,"after":"MA=="}))?;
assert_eq!((window.skip, window.take), (1, 2));
let rows = ["blue", "green"];
let page = connection_from_offset_page(&rows, Some(3), window.skip, Some(window.take))?;
assert!(!page.page_info.has_next_page);
# Ok(())
# }
# example().unwrap();
```

## Parse a query

```rust
use ever_query::{Schema, Scope, parse_query};
use serde_json::json;

# fn example() -> Result<(),Box<dyn std::error::Error>> {
let schema: Schema = serde_json::from_value(json!({
    "resource":"item", "filterable":["price"], "kinds":{"price":"DECIMAL"},
    "sortable":["price"], "selectable":["price"], "expandable":[]
}))?;
let query = parse_query(&json!({
    "filter":{"price":{"gte":"12.30"}}, "sort":"-price",
    "page":{"number":2,"limit":10}
}), Scope::new(&schema))?;
assert_eq!(query.skip(),10);
# Ok(()) }
# assert!(example().is_ok());
```

Supply a trusted schema with explicit lists. Omitted lists permit static paths. Call `validate_query_string_length` before decoding the raw query, and enforce application limits on request bodies. Bind resource access, deleted-row permissions, scope and row visibility in the host. Project authorized JSON records only. Use `QueryError.code` to decide how to respond. Check whether the caller may see a list of allowed names before disclosing it.

Create a separate `DynamicFields` for each scope and register borrowed implementations of `Resolver`. Use the same bindings throughout parsing and translation. Registration requires exclusive access and cannot replace an existing binding. Explicitly remove a prefix when the request no longer uses it or drop the registry. The library stores no global bindings.

Use [the shared grammar](../../spec/query/README.md) with well-formed Unicode and decimal strings for exact input. A schema is required even if it contains only the resource name. Serde JSON preserves field order, `ryu-js` renders numbers, `time` checks instants and `ever-pagination` validates cursor ordering. Use ordinary named fields. Avoid numeric object keys for ordered fields, since JavaScript enumerates array-index keys first.
