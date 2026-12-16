# ever-rules

Validate business conditions, resolve plain JSON paths and evaluate ordered groups. The result includes every matched and failed row plus the paths that could not be resolved or converted.

```rust
use ever_rules::{PatternHost, evaluate_rule_set, validate_rule_set};
use serde_json::json;

struct NoPatterns;
impl PatternHost for NoPatterns {
    fn matches(&self, _: &str, _: &str) -> Option<bool> { None }
}

let rules = [json!({
    "ownerType": "PRICE", "ownerId": "tier-1", "scope": "ITEM",
    "attribute": "item.total", "operator": "GTE", "value": "10.05",
    "valueType": "DECIMAL", "groupIndex": 0, "priority": 0
})];
assert!(validate_rule_set(&rules).is_empty());
let context = json!({"item": {"total": "10.0500"}});
let trace = evaluate_rule_set(&rules, &context, false, &NoPatterns);
assert!(trace.matched);
assert_eq!(trace.matched_rules, ["item.total"]);
```

Choose the scope and verify ownership before evaluating a set. Use decimal strings for exact amounts. Pass calendar days or zoned timestamps. A single matching group suffices. An empty set is unrestricted. A missing path, invalid conversion or unavailable matcher fails that row even under negation.

The host owns ECMAScript execution and resource limits. The library passes only case-sensitive, anchored sources accepted by `ever-regex-safety` and subjects within its UTF-16 limit. The example disables pattern execution. The integration tests exercise a native engine. A production host should apply an execution budget and provide an isolated cache if needed.

[Shared semantics and fixtures](https://github.com/ever-co/primitives/tree/develop/spec/rules)
