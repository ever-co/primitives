# ever-advisory-lock

Derive the one advisory-lock key a resource has in a shared database, from a key-space registry no product can change at runtime.

```rust
use ever_advisory_lock::{Domain, Member, load_registry};

let registry = load_registry(
    r#"{"version":1,"seed":"455645525f443138","products":[{"product":"gauzy","pairRange":{"from":1000,"to":1999},
        "domains":[{"name":"gauzy_timesheet_import","space":"bigint"},
                   {"name":"gauzy_report_build","space":"pair","key1":1001}]}]}"#,
)?;
let domain = Domain::new("gauzy_timesheet_import")?;
let member = Member::new("worker-01")?;
let key = registry.key_for(&domain, &member)?;
assert!(key.bigint().is_some());
assert_eq!(registry.owner_of("gauzy_timesheet_import"), Some("gauzy"));
assert_eq!(
    registry.sql_for(&domain, &member)?,
    format!("SELECT hashtextextended('{}', {});", "gauzy_timesheet_import:worker-01", registry.seed().get())
);
# Ok::<(), ever_advisory_lock::RegistryError>(())
```

Read the published [contract and refusal order](../../spec/advisory-lock/README.md) first. `spec/advisory-lock/registry.json` holds the single database seed plus each product's domains and pair ranges, `spec/advisory-lock/vectors/keys.json` is generated from it by `tools/advisory-lock-vectors.mjs`, and `tools/advisory-lock-registry.mjs` refuses a duplicate domain or an overlapping range in CI. Derive the key and take the lock in the same call site: the crate names the number, the database grants it, and `LockRegistry` refuses a second resource that lands on a number already registered. Handle refusals by `RegistryError::code` and `LockError::code`. A fence is a `MAX_FENCE`-bounded number that only moves when a lease is granted; `ever-lease` pairs it with the holder.
