# ever-regex-safety

Inspect JavaScript whole-value patterns before handing an accepted source to a host. This crate parses syntax and checks structure without executing expressions. It accepts a required case flag. Use the same flag in the host and enforce the subject length limit before every match.

```rust
use ever_regex_safety::{Reject, sanitize_reg_exp, subject_within_limit};

let source = sanitize_reg_exp("[A-Z]{2}", false)?;
assert_eq!(source, "^(?:[A-Z]{2})$");
assert!(subject_within_limit("UK"));
assert_eq!(sanitize_reg_exp("", false), Err(Reject::Empty));
# Ok::<(), Reject>(())
```

Use `describe_pattern` for the decision and `Reject::code` for the portable reason. Both the 256-unit pattern bound and 512-unit subject bound count UTF-16 code units. Use `analyze_pattern` to apply a smaller pattern limit.

The crate checks nesting before recursive parsing. The pinned `oxc_regular_expression` parser and its arena validate ECMAScript grammar. A separate bounded tree checks repetition and ambiguity. A host must use compatible JavaScript semantics and enforce its own execution budget. Acceptance alone gives no execution-time guarantee.

See the [shared contract and fixtures](https://github.com/ever-co/primitives/tree/develop/spec/regex-safety).
