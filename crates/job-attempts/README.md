# ever-job-attempts

Plan the end of one job attempt using caller-supplied millisecond timestamps. A reclaim needs a known start and an age strictly greater than the stale window.

```rust
use ever_job_attempts::{AttemptEndRequest, AttemptStatus, JobAttempt, plan_job_attempt_end};

let attempt = JobAttempt {
    status: AttemptStatus::Running,
    attempt_count: 2,
    started_at_ms: Some(1000),
};
let request = |observed_at_ms| AttemptEndRequest::Reclaim { observed_at_ms, window_ms: 60000 };
assert_eq!(plan_job_attempt_end(attempt, request(61000)), Ok(None));
let plan = plan_job_attempt_end(attempt, request(61001))?.ok_or("expected a plan")?;
assert_eq!(plan.expected, attempt);
assert_eq!(plan.changes.status, AttemptStatus::Cancelled);
assert_eq!(plan.changes.duration_ms, 60001);
# Ok::<(), Box<dyn std::error::Error>>(())
```

The host checks that each value fits the storage column. Match the row identity, scope and expected fields in one update and require one affected row. The [shared contract](../../spec/job-attempts/README.md) defines the time and count limits.
