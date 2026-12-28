# ever-outbox-heads

Pass the unfinished rows of a scoped outbox in order, including any delayed or leased heads. The selector returns indexes into that slice. It preserves encounter order and treats a missing availability time as the Unix epoch. Key comparison is exact.

```rust
use ever_outbox_heads::{OutboxCandidate, select_outbox_heads};

let rows = [
    OutboxCandidate { partition: "order:8", available_at_ms: Some(5_000) },
    OutboxCandidate { partition: "order:8", available_at_ms: None },
    OutboxCandidate { partition: "order:9", available_at_ms: Some(1_000) },
];
assert_eq!(select_outbox_heads(&rows, 2, 1_000), Ok(vec![2]));
assert_eq!(select_outbox_heads(&rows, 2, 5_000), Ok(vec![0, 2]));
```

The host resolves partition keys and persists claims under its transaction locks. The [shared contract](../../spec/outbox-heads/README.md) defines the numeric range, inclusive time check and input requirements. Rust enforces the candidate shape through the borrowed slice and string fields.
