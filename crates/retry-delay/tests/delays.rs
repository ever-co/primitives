// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_retry_delay::{RetryError, RetryJitter, RetryPlan, retry_delay_ms};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Plan {
    max_attempts: i64,
    delays_ms: Vec<i64>,
}

#[derive(Deserialize)]
struct Jitter {
    fraction: f64,
    sample: f64,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    plan: Plan,
    attempt: i64,
    jitter: Option<Jitter>,
    expected: Option<i64>,
    code: Option<String>,
}

#[test]
fn shared_examples() -> Result<(), serde_json::Error> {
    let rows: Vec<Case> = serde_json::from_str(include_str!(
        "../../../spec/retry-delay/vectors/delays.json"
    ))?;
    assert_eq!(rows.len(), 36);
    for row in rows {
        let plan = RetryPlan {
            max_attempts: row.plan.max_attempts,
            delays_ms: &row.plan.delays_ms,
        };
        let jitter = row.jitter.map(|j| RetryJitter {
            fraction: j.fraction,
            sample: j.sample,
        });
        let value = retry_delay_ms(&plan, row.attempt, jitter).map_err(RetryError::code);
        let expected = match row.code.as_deref() {
            Some(code) => Err(code),
            None => Ok(row.expected),
        };
        assert_eq!(value, expected, "{}", row.name);
    }
    Ok(())
}

#[test]
fn rejects_non_finite_jitter() {
    let plan = RetryPlan {
        max_attempts: 2,
        delays_ms: &[100],
    };
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for (fraction, sample) in [(0.0, bad), (bad, 0.5)] {
            let jitter = RetryJitter { fraction, sample };
            assert_eq!(
                retry_delay_ms(&plan, 1, Some(jitter)),
                Err(RetryError::InvalidJitter)
            );
        }
    }
}
