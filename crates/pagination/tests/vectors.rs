// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_pagination::{
    CursorError, KeysetPosition, SortKey, decode_for_sort, decode_keyset, decode_row,
    encode_keyset, encode_row, keyset_limit,
};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", deny_unknown_fields)]
enum Case {
    Row {
        #[serde(rename = "sortValue")]
        sort_value: String,
        id: String,
        sort: Option<Vec<SortKey>>,
        cursor: String,
        fingerprint: Option<String>,
    },
    Keyset {
        #[serde(rename = "updatedAt")]
        updated_at: String,
        id: String,
        cursor: String,
    },
    InvalidRow {
        cursor: Option<String>,
        error: String,
    },
    InvalidKeyset {
        cursor: String,
        error: String,
    },
    Limit {
        limit: Option<f64>,
        expected: u16,
    },
}

#[test]
fn shared_wire_examples() -> Result<(), Box<dyn std::error::Error>> {
    let cases: Vec<Case> = serde_json::from_str(include_str!(
        "../../../spec/pagination/vectors/pagination.json"
    ))?;
    assert_eq!(cases.len(), 52);
    for case in cases {
        match case {
            Case::Row {
                sort_value,
                id,
                sort,
                cursor,
                fingerprint,
            } => {
                let order = sort.as_deref();
                assert_eq!(encode_row(&sort_value, &id, order)?, cursor);
                let position = decode_for_sort(&cursor, order.unwrap_or_default())?;
                assert_eq!(
                    (position.sort_value, position.id, position.fingerprint),
                    (sort_value, id, fingerprint)
                );
            }
            Case::Keyset {
                updated_at,
                id,
                cursor,
            } => {
                let pos = KeysetPosition { updated_at, id };
                assert_eq!(encode_keyset(&pos)?, cursor);
                assert_eq!(decode_keyset(&cursor)?, pos);
            }
            Case::InvalidRow { cursor, error } => {
                assert_eq!(
                    decode_row(cursor.as_deref().unwrap_or_default())
                        .err()
                        .map(CursorError::code),
                    Some(error.as_str())
                );
            }
            Case::InvalidKeyset { cursor, error } => {
                assert_eq!(
                    decode_keyset(&cursor).err().map(CursorError::code),
                    Some(error.as_str())
                );
            }
            Case::Limit { limit, expected } => assert_eq!(keyset_limit(limit), expected),
        }
    }
    Ok(())
}

#[test]
fn changed_order_and_legacy_rows() -> Result<(), CursorError> {
    let order = [SortKey {
        field: "name".into(),
        direction: ever_pagination::Direction::Asc,
    }];
    let ordered = encode_row("value", "id", Some(&order))?;
    assert_eq!(
        decode_for_sort(&ordered, &[]),
        Err(CursorError::SortMismatch)
    );
    let old = encode_row("", "i", None)?;
    assert_eq!(old, "fGk");
    assert_eq!(decode_for_sort(&old, &order)?.id, "i");
    assert_eq!(decode_row("fGl"), Err(CursorError::Invalid));
    Ok(())
}

#[test]
fn encoder_boundaries_and_limits() {
    for number in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(keyset_limit(Some(number)), 200);
    }
    for text in ["雪".repeat(128), "x".repeat(383)] {
        assert_eq!(encode_row(&text, "i", None), Err(CursorError::Validation));
    }
    assert_eq!(encode_row("x", "", None), Err(CursorError::Validation));
    for raw in ["🌿", "x", "é".repeat(512).as_str()] {
        assert_eq!(decode_row(raw), Err(CursorError::Invalid));
    }
}
