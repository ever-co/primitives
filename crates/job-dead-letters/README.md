# ever-job-dead-letters

Plan a conditional change to a dead letter after a replay or discard decision. A replay requires a stored payload. A discard needs an explicit reason limit in UTF-16 units.

```rust
use ever_job_dead_letters::{
    DeadLetterCondition, DeadLetterDecision, DeadLetterSnapshot, DeadLetterStatus,
    MetadataPatch, plan_dead_letter_decision,
};

let row = DeadLetterSnapshot { status: DeadLetterStatus::New, has_payload: true };
let decision = DeadLetterDecision::Replay {
    at_ms: 2000, actor_id: Some("operator-8"), replayed_job_id: Some("retry-47"),
};
let plan = plan_dead_letter_decision(row, decision)?;
assert_eq!(plan.expected, DeadLetterCondition::NewWithPayload);
assert_eq!(plan.metadata_patch, MetadataPatch::ReplayedJobId("retry-47"));
# Ok::<(), ever_job_dead_letters::DeadLetterError>(())
```

Record replay after the queue acknowledges the submission. Check the original row and scope with the plan's condition, apply the changes and merge the patch atomically. Keep the failed job ID. Require exactly one changed row and reconcile any uncertain submission. The planner makes no queue or database calls.

The plan borrows strings from the request. Supply complete identifiers. A discard reason is trimmed using ECMAScript whitespace. A limit that cuts through a supplementary character returns `DeadLetterError::InvalidText`.
