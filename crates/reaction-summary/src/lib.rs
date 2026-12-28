// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use std::collections::{HashMap, HashSet};
use std::fmt;

const LIMIT: i64 = 9_007_199_254_740_991;

/// One observation from a scoped read. A missing time sorts after all known times.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReactionRow<'a> {
    pub record_id: &'a str,
    pub emoji: Option<&'a str>,
    pub actor_id: Option<&'a str>,
    pub occurred_at_ms: Option<i64>,
}

/// Each index refers to the original input. The number of selected rows is the count.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReactionGroup<'a> {
    pub record_id: &'a str,
    pub emoji: &'a str,
    pub row_indexes: Vec<usize>,
    pub viewer_index: Option<usize>,
}

/// An observation time is outside the shared integer range.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidReaction;

impl InvalidReaction {
    pub const fn code(self) -> &'static str {
        "REACTION_INPUT_INVALID"
    }
}

impl fmt::Display for InvalidReaction {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for InvalidReaction {}

/// Keep the earliest observation for each actor, record and emoji. Input order breaks ties.
pub fn summarize_reactions<'a>(
    rows: &[ReactionRow<'a>],
    record_ids: &[&str],
    viewer_id: Option<&str>,
) -> Result<Vec<ReactionGroup<'a>>, InvalidReaction> {
    let order: HashMap<_, _> = record_ids
        .iter()
        .enumerate()
        .map(|(index, id)| (*id, index))
        .collect();
    let mut events = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        if row
            .occurred_at_ms
            .is_some_and(|t| !(-LIMIT..=LIMIT).contains(&t))
        {
            return Err(InvalidReaction);
        }
        let (Some(emoji), Some(actor)) = (row.emoji, row.actor_id) else {
            continue;
        };
        if !emoji.is_empty() && !actor.is_empty() && order.contains_key(row.record_id) {
            events.push((
                row.occurred_at_ms.unwrap_or(i64::MAX),
                index,
                row.record_id,
                emoji,
                actor,
            ));
        }
    }

    events.sort_unstable_by_key(|&(time, index, ..)| (time, index));
    let mut seen = HashSet::new();
    let mut positions = HashMap::new();
    let mut groups = Vec::new();
    for (_, index, record_id, emoji, actor) in events {
        if !seen.insert((record_id, emoji, actor)) {
            continue;
        }
        let position = positions.entry((record_id, emoji)).or_insert_with(|| {
            groups.push(ReactionGroup {
                record_id,
                emoji,
                row_indexes: Vec::new(),
                viewer_index: None,
            });
            groups.len() - 1
        });
        let group = &mut groups[*position];
        group.row_indexes.push(index);
        if Some(actor) == viewer_id {
            group.viewer_index = Some(index);
        }
    }
    // A stable sort preserves the order of first use within a record.
    groups.sort_by_key(|group| order[group.record_id]);
    Ok(groups)
}
