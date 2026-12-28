# ever-reaction-summary

Group rows for records the reader can see. Each index points to a row in the original slice, so the host can supply display details without passing profiles into the library.

```rust
use ever_reaction_summary::{ReactionRow, summarize_reactions};

let row = ReactionRow {
    record_id: "note",
    actor_id: Some("kai"),
    emoji: Some("👏"),
    occurred_at_ms: Some(30),
};
let rows = [row, ReactionRow { occurred_at_ms: Some(10), ..row }];
let groups = summarize_reactions(&rows, &["note"], Some("kai"))?;
assert_eq!(groups[0].row_indexes, [1]);
assert_eq!(groups[0].viewer_index, Some(1));
# Ok::<(), ever_reaction_summary::InvalidReaction>(())
```

The count is the number of selected indexes. Supply one record type and scope per read. Unknown times follow known times. The [shared contract](../../spec/reaction-summary/README.md) defines bounds and ordering.
