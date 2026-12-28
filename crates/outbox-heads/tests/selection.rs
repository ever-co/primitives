// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_outbox_heads::{OutboxCandidate, SelectionError, select_outbox_heads};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Row {
    partition: String,
    available_at_ms: Option<i64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Case {
    name: String,
    candidates: Vec<Row>,
    limit: i64,
    now_ms: i64,
    expected: Option<Vec<usize>>,
    code: Option<String>,
}

#[test]
fn shared_selection_cases() -> Result<(), serde_json::Error> {
    let cases: Vec<Case> = serde_json::from_str(include_str!(
        "../../../spec/outbox-heads/vectors/selection.json"
    ))?;
    assert_eq!(cases.len(), 24);
    for case in cases {
        let rows: Vec<_> = case
            .candidates
            .iter()
            .map(|r| OutboxCandidate {
                partition: &r.partition,
                available_at_ms: r.available_at_ms,
            })
            .collect();
        let actual = select_outbox_heads(&rows, case.limit, case.now_ms);
        match actual {
            Ok(positions) => {
                assert!(case.code.is_none(), "{}", case.name);
                assert_eq!(Some(positions), case.expected, "{}", case.name);
            }
            Err(error) => {
                assert!(case.expected.is_none(), "{}", case.name);
                assert_eq!(Some(error.code()), case.code.as_deref(), "{}", case.name);
            }
        }
    }
    Ok(())
}

#[test]
fn priority_and_numeric_edges() {
    let row = OutboxCandidate {
        partition: "pending",
        available_at_ms: Some(i64::MIN),
    };
    assert_eq!(
        select_outbox_heads(&[row], -1, i64::MAX),
        Err(SelectionError::InvalidLimit)
    );
    assert_eq!(
        select_outbox_heads(&[row], 0, 0),
        Err(SelectionError::InvalidTime)
    );
    assert_eq!(
        select_outbox_heads(&[], 1, i64::MIN),
        Err(SelectionError::InvalidTime)
    );
}

#[test]
fn compare_every_four_row_combination() -> Result<(), SelectionError> {
    let choices: Vec<_> = ["A", "B"]
        .into_iter()
        .flat_map(|partition| {
            [None, Some(1), Some(2)]
                .into_iter()
                .map(move |available_at_ms| OutboxCandidate {
                    partition,
                    available_at_ms,
                })
        })
        .collect();
    let mut checks = 0;
    for n in 0..choices.len().pow(4) {
        let rows: Vec<_> = (0..4)
            .map(|p| choices[n / choices.len().pow(p) % choices.len()])
            .collect();
        for now in 0..=2 {
            for limit in 0..=2 {
                let expected: Vec<_> = rows
                    .iter()
                    .enumerate()
                    .filter(|(i, row)| {
                        rows[..*i].iter().all(|r| r.partition != row.partition)
                            && row.available_at_ms.unwrap_or(0) <= now
                    })
                    .map(|(i, _)| i)
                    .take(limit as usize)
                    .collect();
                assert_eq!(select_outbox_heads(&rows, limit, now)?, expected);
                checks += 1;
            }
        }
    }
    assert_eq!(checks, 11_664);
    Ok(())
}
