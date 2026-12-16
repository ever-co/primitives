# ever-pagination

Read and write the same opaque positions as `@ever-co/pagination`. Both packages use the same [wire examples](https://github.com/ever-co/primitives/tree/develop/spec/pagination).

```rust
use ever_pagination::{CursorError, Direction, SortKey, decode_for_sort, encode_row};

let order = [SortKey { field: "name".into(), direction: Direction::Asc }];
let token = encode_row("Amber", "row-7", Some(&order))?;
let row = decode_for_sort(&token, &order)?;
assert_eq!(row.id, "row-7");
# Ok::<(), CursorError>(())
```

Pass canonical sort text including the original precision of timestamps. Use `None` for the legacy two-field row format and `Some(&[])` for a declared empty sort. For a database timestamp and UUID use `KeysetPosition`, `encode_keyset` and `decode_keyset`. Always scope the underlying query independently.

The base64 crate handles canonical unpadded encoding. Serde and serde_json provide the versioned wire record with a fixed key order. All validation runs locally without a clock, network or database.
