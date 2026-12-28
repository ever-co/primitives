// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_job_dead_letters::{
    DeadLetterChanges, DeadLetterCondition, DeadLetterDecision, DeadLetterError, DeadLetterPlan,
    DeadLetterSnapshot, DeadLetterStatus, MetadataPatch, plan_dead_letter_decision,
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    name: String,
    snapshot: Value,
    decision: Value,
    expected: Option<Value>,
    code: Option<String>,
}

fn evaluate<'a>(
    snapshot: &Value,
    request: &'a Value,
) -> Result<DeadLetterPlan<'a>, DeadLetterError> {
    use DeadLetterError::{InvalidState, InvalidText, InvalidTime};
    let row = DeadLetterSnapshot {
        status: match snapshot["status"].as_str() {
            Some("NEW") => DeadLetterStatus::New,
            Some("REPLAYED") => DeadLetterStatus::Replayed,
            Some("DISCARDED") => DeadLetterStatus::Discarded,
            _ => return Err(InvalidState),
        },
        has_payload: snapshot["hasPayload"].as_bool().ok_or(InvalidState)?,
    };
    let at_ms = request["atMs"].as_i64().ok_or(InvalidTime)?;
    let optional = |key: &str| {
        request
            .get(key)
            .map(|v| v.as_str().ok_or(InvalidText))
            .transpose()
    };
    let actor_id = optional("actorId")?;
    let decision = match request["kind"].as_str() {
        Some("replay") => DeadLetterDecision::Replay {
            at_ms,
            actor_id,
            replayed_job_id: optional("replayedJobId")?,
        },
        Some("discard") => DeadLetterDecision::Discard {
            at_ms,
            actor_id,
            reason: request["reason"].as_str().ok_or(InvalidText)?,
            max_reason_units: request["maxReasonUnits"].as_i64().ok_or(InvalidText)?,
        },
        _ => return Err(InvalidState),
    };
    plan_dead_letter_decision(row, decision)
}

fn encode(plan: DeadLetterPlan<'_>) -> Value {
    let expected = match plan.expected {
        DeadLetterCondition::New => json!({"status":"NEW"}),
        DeadLetterCondition::NewWithPayload => json!({"status":"NEW","hasPayload":true}),
    };
    let changes = match plan.changes {
        DeadLetterChanges::Replayed {
            replayed_at_ms,
            replayed_by_user_id,
        } => {
            let mut fields = json!({"status":"REPLAYED","replayedAtMs":replayed_at_ms});
            if let Some(actor) = replayed_by_user_id {
                fields["replayedByUserId"] = json!(actor);
            }
            fields
        }
        DeadLetterChanges::Discarded {
            discarded_at_ms,
            discarded_reason,
        } => json!({
            "status":"DISCARDED","discardedAtMs":discarded_at_ms,"discardedReason":discarded_reason
        }),
    };
    let patch = match plan.metadata_patch {
        MetadataPatch::Unchanged => json!({}),
        MetadataPatch::ReplayedJobId(id) => json!({"replayedJobId":id}),
        MetadataPatch::DiscardedByUserId(id) => json!({"discardedByUserId":id}),
    };
    json!({"expected":expected,"changes":changes,"metadataPatch":patch})
}

#[test]
fn shared_decisions() -> Result<(), serde_json::Error> {
    let rows: Vec<Case> = serde_json::from_str(include_str!(
        "../../../spec/job-dead-letters/vectors/decisions.json"
    ))?;
    assert_eq!(rows.len(), 37);
    for row in rows {
        let actual = evaluate(&row.snapshot, &row.decision)
            .map(encode)
            .map_err(DeadLetterError::code);
        let expected = match (row.code.as_deref(), row.expected) {
            (Some(code), None) => Err(code),
            (None, Some(value)) => Ok(value),
            _ => panic!("missing or ambiguous result in {}", row.name),
        };
        assert_eq!(actual, expected, "{}", row.name);
    }
    Ok(())
}

const NEW: DeadLetterSnapshot = DeadLetterSnapshot {
    status: DeadLetterStatus::New,
    has_payload: true,
};

fn discard(reason: &str, max_reason_units: i64) -> DeadLetterDecision<'_> {
    DeadLetterDecision::Discard {
        at_ms: 0,
        actor_id: None,
        reason,
        max_reason_units,
    }
}

#[test]
fn check_every_utf16_prefix() {
    let mixed = "a🟠b🍊c".repeat(40);
    let units: Vec<_> = mixed.encode_utf16().collect();
    for limit in 1..=units.len() {
        let result = plan_dead_letter_decision(NEW, discard(&mixed, limit as i64));
        match String::from_utf16(&units[..limit]) {
            Ok(text) => assert_eq!(
                result.map(|p| p.changes),
                Ok(DeadLetterChanges::Discarded {
                    discarded_at_ms: 0,
                    discarded_reason: &text,
                })
            ),
            Err(_) => assert_eq!(result, Err(DeadLetterError::InvalidText)),
        }
    }
}

#[test]
fn trim_the_ecmascript_set_without_losing_other_characters() {
    for point in (0..=0x3000).chain([0xfeff]) {
        let Some(c) = char::from_u32(point) else {
            continue;
        };
        let space = matches!(point,9..=13|32|160|0x1680|0x2000..=0x200a|0x2028|0x2029|0x202f|0x205f|0x3000|0xfeff);
        let input = format!("{c}abc{c}");
        let result = plan_dead_letter_decision(NEW, discard(&input, 10));
        assert_eq!(
            result.map(|p| p.changes),
            Ok(DeadLetterChanges::Discarded {
                discarded_at_ms: 0,
                discarded_reason: if space { "abc" } else { &input },
            }),
            "U+{point:04X}"
        );
    }
}

#[test]
fn check_state_before_time_and_text() {
    for at_ms in [i64::MIN, i64::MAX] {
        let action = DeadLetterDecision::Replay {
            at_ms,
            actor_id: Some(""),
            replayed_job_id: None,
        };
        for status in [DeadLetterStatus::Discarded, DeadLetterStatus::Replayed] {
            assert_eq!(
                plan_dead_letter_decision(DeadLetterSnapshot { status, ..NEW }, action),
                Err(DeadLetterError::InvalidState)
            );
        }
        assert_eq!(
            plan_dead_letter_decision(
                DeadLetterSnapshot {
                    has_payload: false,
                    ..NEW
                },
                action
            ),
            Err(DeadLetterError::InvalidState)
        );
        assert_eq!(
            plan_dead_letter_decision(NEW, action),
            Err(DeadLetterError::InvalidTime)
        );
    }
}

#[test]
fn never_shorten_the_actor_or_replay_identifier() -> Result<(), DeadLetterError> {
    let id = "part🍊".repeat(100);
    let plan = plan_dead_letter_decision(
        NEW,
        DeadLetterDecision::Replay {
            at_ms: -9_007_199_254_740_991,
            actor_id: Some(&id),
            replayed_job_id: Some(&id),
        },
    )?;
    assert_eq!(plan.metadata_patch, MetadataPatch::ReplayedJobId(&id));
    assert_eq!(
        plan.changes,
        DeadLetterChanges::Replayed {
            replayed_at_ms: -9_007_199_254_740_991,
            replayed_by_user_id: Some(&id),
        }
    );
    Ok(())
}
