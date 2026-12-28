// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_reaction_summary::{ReactionGroup, ReactionRow, summarize_reactions};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Row {
    record_id: String,
    emoji: Option<String>,
    actor_id: Option<String>,
    occurred_at_ms: Option<i64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Group {
    record_id: String,
    emoji: String,
    row_indexes: Vec<usize>,
    viewer_index: Option<usize>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Case {
    name: String,
    rows: Vec<Row>,
    record_ids: Vec<String>,
    viewer_id: Option<String>,
    expected: Option<Vec<Group>>,
    code: Option<String>,
}

#[test]
fn shared_cases() -> Result<(), serde_json::Error> {
    let cases: Vec<Case> = serde_json::from_str(include_str!(
        "../../../spec/reaction-summary/vectors/summary.json"
    ))?;
    assert_eq!(cases.len(), 19);
    for case in cases {
        let rows: Vec<_> = case
            .rows
            .iter()
            .map(|row| ReactionRow {
                record_id: &row.record_id,
                emoji: row.emoji.as_deref(),
                actor_id: row.actor_id.as_deref(),
                occurred_at_ms: row.occurred_at_ms,
            })
            .collect();
        let records: Vec<_> = case.record_ids.iter().map(String::as_str).collect();
        let actual = summarize_reactions(&rows, &records, case.viewer_id.as_deref());
        let expected = case.expected.as_ref().map(|groups| {
            groups
                .iter()
                .map(|group| ReactionGroup {
                    record_id: &group.record_id,
                    emoji: &group.emoji,
                    row_indexes: group.row_indexes.clone(),
                    viewer_index: group.viewer_index,
                })
                .collect::<Vec<_>>()
        });
        match actual {
            Ok(groups) => {
                assert!(case.code.is_none(), "{}", case.name);
                assert_eq!(Some(groups), expected, "{}", case.name);
            }
            Err(error) => {
                assert!(expected.is_none(), "{}", case.name);
                assert_eq!(Some(error.code()), case.code.as_deref(), "{}", case.name);
            }
        }
    }
    Ok(())
}

#[test]
fn earliest_rows_per_actor_even_when_the_viewer_is_absent()
-> Result<(), ever_reaction_summary::InvalidReaction> {
    let options = [None, Some(-1), Some(0), Some(1)];
    for n in 0..options.len().pow(5) {
        let rows: Vec<_> = (0..5)
            .map(|i| ReactionRow {
                record_id: "r",
                emoji: Some("+"),
                actor_id: Some(if i % 2 == 0 { "a" } else { "b" }),
                occurred_at_ms: options[n / options.len().pow(i) % options.len()],
            })
            .collect();
        let rank = |i: usize| (rows[i].occurred_at_ms.unwrap_or(i64::MAX), i);
        let mut winners: Vec<_> = (0..rows.len())
            .filter(|&i| {
                !(0..rows.len()).any(|j| rows[j].actor_id == rows[i].actor_id && rank(j) < rank(i))
            })
            .collect();
        winners.sort_by_key(|&i| rank(i));
        for viewer in [Some("a"), Some("b"), None] {
            let actual = summarize_reactions(&rows, &["r"], viewer)?;
            assert_eq!(actual.len(), 1);
            assert_eq!(actual[0].row_indexes, winners);
            assert_eq!(
                actual[0].viewer_index,
                winners
                    .iter()
                    .copied()
                    .find(|&i| rows[i].actor_id == viewer)
            );
        }
    }
    Ok(())
}

#[test]
fn validate_time_even_for_an_unselected_record() {
    for occurred_at_ms in [i64::MAX, i64::MIN] {
        let row = ReactionRow {
            record_id: "ignored",
            emoji: None,
            actor_id: None,
            occurred_at_ms: Some(occurred_at_ms),
        };
        assert!(summarize_reactions(&[row], &[], None).is_err());
    }
}
