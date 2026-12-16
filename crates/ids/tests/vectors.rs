// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_ids::{IdError, is_sortable_id, is_uuid_v4, sortable_id, uuid_v4};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", deny_unknown_fields)]
enum Case {
    SortableId {
        #[serde(rename = "timestampMs")]
        timestamp_ms: i64,
        entropy: Vec<u8>,
        prefix: String,
        expected: Option<String>,
        error: Option<String>,
    },
    UuidV4 {
        entropy: Vec<u8>,
        expected: Option<String>,
        error: Option<String>,
    },
    IsSortableId {
        value: String,
        prefix: String,
        expected: bool,
    },
    IsUuidV4 {
        value: String,
        expected: bool,
    },
}

fn compare(actual: Result<String, IdError>, expected: Option<String>, error: Option<String>) {
    assert_ne!(expected.is_some(), error.is_some());
    match actual {
        Ok(value) => assert_eq!(Some(value), expected),
        Err(e) => assert_eq!(Some(e.code()), error.as_deref()),
    }
}

#[test]
fn shared_vectors() -> Result<(), serde_json::Error> {
    let cases: Vec<Case> =
        serde_json::from_str(include_str!("../../../spec/ids/vectors/ids.json"))?;
    assert!(!cases.is_empty());
    for case in cases {
        match case {
            Case::SortableId {
                timestamp_ms,
                entropy,
                prefix,
                expected,
                error,
            } => compare(
                sortable_id(timestamp_ms, &entropy, &prefix),
                expected,
                error,
            ),
            Case::UuidV4 {
                entropy,
                expected,
                error,
            } => compare(uuid_v4(&entropy), expected, error),
            Case::IsSortableId {
                value,
                prefix,
                expected,
            } => assert_eq!(is_sortable_id(&value, &prefix), expected, "{value}"),
            Case::IsUuidV4 { value, expected } => {
                assert_eq!(is_uuid_v4(&value), expected, "{value}")
            }
        }
    }
    Ok(())
}

#[test]
fn event_times_sort_before_entropy() -> Result<(), IdError> {
    let mut keys = std::collections::BTreeSet::new();
    for n in 0..500_u16 {
        let mut entropy = [0; 10];
        entropy[8..].copy_from_slice(&n.to_be_bytes());
        let key = sortable_id(1000, &entropy, "evt")?;
        assert!(is_sortable_id(&key, "evt"));
        assert!(keys.insert(key));
    }
    assert!(sortable_id(1000, &[255; 10], "evt")? < sortable_id(1001, &[0; 10], "evt")?);
    Ok(())
}

#[test]
fn validation_order_and_unicode() {
    assert_eq!(sortable_id(-1, &[], "-"), Err(IdError::Timestamp));
    assert_eq!(sortable_id(0, &[], "-"), Err(IdError::Prefix));
    assert!(!is_sortable_id("🛒0000000000000000000000", ""));
    assert!(!is_uuid_v4("🛒0000-0000-4000-8000-000000000000"));
}
