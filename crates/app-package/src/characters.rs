// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use serde_json::Value;
use std::sync::LazyLock;

/// First character of each run. Runs with and without a meaning take turns. The first one has a
/// meaning.
static STARTS: LazyLock<Vec<u64>> = LazyLock::new(|| {
    let table: Option<Value> = serde_json::from_str(include_str!("characters.json")).ok();
    let runs = table.as_ref().and_then(|table| table["runs"].as_array());
    let lengths = runs.into_iter().flatten().filter_map(Value::as_u64);
    let next = |start: &mut u64, length| {
        *start += length;
        Some(*start - length)
    };
    lengths.scan(0, next).collect()
});

/// Whether every character of the text has a meaning in the one version of Unicode that packages use.
/// What the toolchain knows does not count, so the answer stays the same when it is updated.
pub(crate) fn is_assigned(text: &str) -> bool {
    text.is_ascii()
        || text.chars().all(|character| {
            let code = u64::from(u32::from(character));
            STARTS.partition_point(|&start| start <= code) % 2 == 1
        })
}
