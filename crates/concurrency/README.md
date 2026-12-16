# ever-concurrency

Resolve numeric revision requirements before a conditional update.

```rust
use ever_concurrency::{Version, bump_version, evaluate_precondition, Operation, Precondition};

let current = Version::new(5)?;
let check = evaluate_precondition(Operation::RequiredWrite, Some("3, 5"), true, Some(current));
if let Precondition::Proceed { expected: Some(version), .. } = check {
    let next = bump_version(version.get())?;
    assert_eq!(next.entity_tag(), "\"6\"");
    // Match the row, tenant and revision 5 in the same update that sets revision 6.
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

[Shared contract](../../spec/concurrency/README.md)

Pass the first header value. The compatibility parser accepts weak and unquoted numeric tags. Apply any stricter transport policy first. Interpret a deferred wildcard as `None` and use `Expectation::resolve` for deferred checks before writing. A missing row supplies no predicate. Reader errors propagate. The version limit is the largest integer both runtimes can represent safely.

Check the increment before the write. A zero legacy revision starts at one. Interpret the affected count only after the scoped update. An observed revision outside the original list never becomes the client's predicate.
