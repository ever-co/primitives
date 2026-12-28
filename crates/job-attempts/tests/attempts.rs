// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_job_attempts::{
    AttemptEndPlan, AttemptEndRequest, AttemptError, AttemptStatus, JobAttempt,
    plan_job_attempt_end,
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    name: String,
    attempt: Value,
    request: Value,
    expected: Option<Value>,
    code: Option<String>,
}

fn evaluate(attempt: &Value, request: &Value) -> Result<Option<AttemptEndPlan>, AttemptError> {
    use AttemptError::{InvalidState, InvalidTime};
    let snapshot = JobAttempt {
        status: attempt["status"].as_str().ok_or(InvalidState)?.parse()?,
        attempt_count: attempt["attemptCount"].as_i64().ok_or(InvalidState)?,
        started_at_ms: match attempt.get("startedAtMs") {
            Some(Value::Null) => None,
            Some(value) => Some(value.as_i64().ok_or(InvalidTime)?),
            None => return Err(InvalidTime),
        },
    };
    let decision = match request["kind"].as_str() {
        Some("finish") => AttemptEndRequest::Finish {
            status: request["status"].as_str().ok_or(InvalidState)?.parse()?,
            finished_at_ms: request["finishedAtMs"].as_i64().ok_or(InvalidTime)?,
            attempt_count: request
                .get("attemptCount")
                .map(|v| v.as_i64().ok_or(InvalidState))
                .transpose()?,
            duration_ms: request["durationMs"].as_f64(),
        },
        Some("reclaim") => AttemptEndRequest::Reclaim {
            observed_at_ms: request["observedAtMs"].as_i64().ok_or(InvalidTime)?,
            window_ms: request["windowMs"].as_i64().ok_or(InvalidTime)?,
        },
        _ => return Err(InvalidState),
    };
    plan_job_attempt_end(snapshot, decision)
}

fn encode(plan: AttemptEndPlan) -> Value {
    json!({
        "expected": {
            "status": plan.expected.status.as_str(),
            "startedAtMs": plan.expected.started_at_ms,
            "attemptCount": plan.expected.attempt_count,
        },
        "changes": {
            "status": plan.changes.status.as_str(),
            "attemptCount": plan.changes.attempt_count,
            "finishedAtMs": plan.changes.finished_at_ms,
            "durationMs": plan.changes.duration_ms,
        }
    })
}

#[test]
fn shared_examples() -> Result<(), serde_json::Error> {
    let rows: Vec<Case> = serde_json::from_str(include_str!(
        "../../../spec/job-attempts/vectors/attempts.json"
    ))?;
    assert_eq!(rows.len(), 30);
    for row in rows {
        let actual = evaluate(&row.attempt, &row.request)
            .map(|plan| plan.map(encode))
            .map_err(AttemptError::code);
        let expected = match row.code.as_deref() {
            Some(code) => Err(code),
            None => Ok(row.expected),
        };
        assert_eq!(actual, expected, "{}", row.name);
    }
    Ok(())
}

const OPEN: JobAttempt = JobAttempt {
    status: AttemptStatus::Running,
    attempt_count: 2,
    started_at_ms: Some(100),
};

fn finish(stated: Option<f64>) -> AttemptEndRequest {
    AttemptEndRequest::Finish {
        status: AttemptStatus::Succeeded,
        finished_at_ms: 300,
        attempt_count: None,
        duration_ms: stated,
    }
}

#[test]
fn measured_durations_and_fallbacks() {
    for (ms, expected) in [
        (0.999, 0),
        (-0.0, 0),
        (f64::NAN, 200),
        (f64::INFINITY, 200),
        (f64::NEG_INFINITY, 200),
    ] {
        let plan = plan_job_attempt_end(OPEN, finish(Some(ms)));
        assert_eq!(
            plan.map(|p| p.map(|x| x.changes.duration_ms)),
            Ok(Some(expected))
        );
    }
    assert_eq!(
        plan_job_attempt_end(OPEN, finish(Some(9_007_199_254_740_992.0))),
        Err(AttemptError::InvalidTime)
    );
}

#[test]
fn rejects_extreme_clocks_before_arithmetic() {
    for time in [i64::MIN, i64::MAX] {
        let invalid = JobAttempt {
            started_at_ms: Some(time),
            ..OPEN
        };
        assert_eq!(
            plan_job_attempt_end(invalid, finish(None)),
            Err(AttemptError::InvalidTime)
        );
        let request = AttemptEndRequest::Reclaim {
            observed_at_ms: time,
            window_ms: 1,
        };
        assert_eq!(
            plan_job_attempt_end(OPEN, request),
            Err(AttemptError::InvalidTime)
        );
    }
    let old = JobAttempt {
        started_at_ms: Some(-9_007_199_254_740_991),
        ..OPEN
    };
    assert_eq!(
        plan_job_attempt_end(old, finish(None)),
        Err(AttemptError::InvalidTime)
    );
    assert_eq!(
        plan_job_attempt_end(old, finish(Some(4.0))).map(|p| p.map(|x| x.changes.duration_ms)),
        Ok(Some(4))
    );
}

#[test]
fn rejects_closed_attempts_and_unsafe_counts() {
    for status in [
        AttemptStatus::Succeeded,
        AttemptStatus::Failed,
        AttemptStatus::Cancelled,
        AttemptStatus::SkippedOverlap,
        AttemptStatus::SkippedPaused,
    ] {
        let closed = JobAttempt { status, ..OPEN };
        let request = AttemptEndRequest::Reclaim {
            observed_at_ms: 300,
            window_ms: 1,
        };
        assert_eq!(
            plan_job_attempt_end(closed, request),
            Err(AttemptError::InvalidState)
        );
        assert_eq!(
            plan_job_attempt_end(closed, finish(None)),
            Err(AttemptError::InvalidState)
        );
    }
    for count in [-1, 0, 9_007_199_254_740_992, i64::MAX] {
        let invalid = JobAttempt {
            attempt_count: count,
            ..OPEN
        };
        assert_eq!(
            plan_job_attempt_end(invalid, finish(None)),
            Err(AttemptError::InvalidState)
        );
        let request = AttemptEndRequest::Finish {
            status: AttemptStatus::Failed,
            attempt_count: Some(count),
            duration_ms: None,
            finished_at_ms: 300,
        };
        assert_eq!(
            plan_job_attempt_end(OPEN, request),
            Err(AttemptError::InvalidState)
        );
    }
}
