// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_query::{
    connection_from_offset_page, encode_offset_cursor, read_cursor_offset,
    resolve_connection_window,
};
use serde_json::{Value, json};
use std::error::Error;

type Test = Result<(), Box<dyn Error>>;

fn vectors() -> Result<Value, serde_json::Error> {
    serde_json::from_str(include_str!("../../../spec/query/vectors/connections.json"))
}

#[test]
fn positions_have_a_single_spelling() -> Test {
    let v = vectors()?;
    for case in v["cursors"].as_array().ok_or("cursors")? {
        let n = case["offset"].as_u64().ok_or("offset")?;
        let cursor = case["cursor"].as_str().ok_or("cursor")?;
        assert_eq!(encode_offset_cursor(n)?, cursor);
        assert_eq!(read_cursor_offset(cursor)?, n);
    }
    for case in v["invalidCursors"].as_array().ok_or("invalid cursors")? {
        let error = read_cursor_offset(case.as_str().ok_or("cursor")?)
            .err()
            .ok_or("accepted malformed cursor")?;
        assert_eq!(error.code, "PAGINATION_CURSOR_INVALID");
    }
    assert!(encode_offset_cursor(9_007_199_254_740_992).is_err());
    Ok(())
}

#[test]
fn windows_validate_before_fetch() -> Test {
    let v = vectors()?;
    for case in v["windows"].as_array().ok_or("windows")? {
        let result = resolve_connection_window(&case["input"]);
        if let Some(code) = case["error"].as_str() {
            assert_eq!(
                result.err().ok_or("accepted invalid window")?.code,
                code,
                "{case}"
            );
        } else {
            assert_eq!(serde_json::to_value(result?)?, case["expected"], "{case}");
        }
    }
    Ok(())
}

#[test]
fn borrowed_connections_match_the_wire_format() -> Test {
    let v = vectors()?;
    for case in v["pages"].as_array().ok_or("pages")? {
        let rows = case["items"].as_array().ok_or("items")?;
        let connection = connection_from_offset_page(
            rows,
            case["total"].as_u64(),
            case["skip"].as_u64().ok_or("skip")?,
            case["take"].as_u64(),
        )?;
        assert_eq!(
            serde_json::to_value(connection)?,
            case["expected"],
            "{case}"
        );
    }
    assert!(connection_from_offset_page(&[1, 2], None, 9_007_199_254_740_991, None).is_err());
    assert!(connection_from_offset_page(&[1], Some(u64::MAX), 0, None).is_err());
    assert!(connection_from_offset_page(&[1], None, 0, Some(u64::MAX)).is_err());
    Ok(())
}

#[test]
fn the_next_cursor_is_accepted_until_the_depth_limit() -> Test {
    let mut after = None;
    for start in 0..=1000 {
        let window = resolve_connection_window(&json!({"first":1,"after":after}))?;
        assert_eq!(window.skip, start);
        let rows = [start];
        let connection =
            connection_from_offset_page(&rows, Some(1002), window.skip, Some(window.take))?;
        assert_eq!(connection.page_info.has_next_page, start < 1000);
        after = connection.page_info.end_cursor;
    }
    let final_page = resolve_connection_window(&json!({"first":1,"after":after}));
    assert_eq!(
        final_page.err().ok_or("accepted deep page")?.code,
        "QUERY_PAGE_LIMIT_EXCEEDED"
    );
    Ok(())
}
