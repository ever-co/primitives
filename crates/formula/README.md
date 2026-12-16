# ever-formula

Compile a restricted expression against a schema. Use the same checked plan with scoped data from one or more records. The engine is synchronous, does no I/O and reads no global clock.

```rust
use ever_formula::{Budget, Type, compile};
use serde_json::json;

# fn example() -> Result<(), &'static str> {
let schema = Type::from_schema(&json!({
    "kind":"record", "fields":{"subtotal":{"kind":"number"}}
})).ok_or("schema")?;
let plan = compile("round(subtotal * 1.2, 0.01)", &schema).map_err(|_|"compile")?;
let value = plan.evaluate(&json!({"subtotal":"12.30"}), None, &mut Budget::default())
    .map_err(|e|e.code)?;
assert_eq!(value.to_plain()?, json!("14.76"));
# Ok(()) }
# assert!(example().is_ok());
```

Check errors before saving or authorizing anything. Use decimal strings for exact input, including durations in seconds. Supply the same YYYY-MM-DD business date to every host that evaluates `today()`. Share one budget across a batch when the batch has a fixed allowance.

## Extension points

Register trusted functions on a `Catalogue` and use `compile_with`. The plan keeps a snapshot of the catalogue and its schema. Implement `Function::step` to request arguments by index, one at a time, or return a typed result. An extension can skip an unused branch. Reading an argument twice is an error. Reuse its previously computed value instead. Charge the budget for work inside the extension. Implementations run inside the application and must be trusted, deterministic and panic-free.

`evaluate_conditions` accepts a host pattern matcher and returns the ordered rule trace. Form DATE comparisons interpret an offset-free timestamp as UTC. Stored datetime fields require an explicit zone or integer milliseconds. The caller owns authorization, matcher limits and diagnostic handling.

## Data boundaries

Share expression text, plain JSON values and scoped schemas. Compile text on the side executing it. UTF-16 offsets refer to the original source. Supply well-formed Unicode. Each JSON record type is distinct. To share record identities across fields, build the schema in code and clone the record type. JSON schema import supports 32 levels of nesting. Keep input payload sizes within application limits. The step budget covers evaluation and excludes schema construction and copying entire JSON records.

`ever-money` handles exact decimal calculations. `ever-rules` evaluates form conditions. `time` handles checked calendar arithmetic, `ryu-js` renders numeric inputs as JavaScript does, and Serde provides the JSON interface. The [shared contract](../../spec/formula/README.md) defines the examples and digest formats.
