// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_recurrence::{
    Calendar, MAX_PREVIEW, RecurrenceError, Rule, add_days_to_day, add_months_to_day, days_between,
    is_real_day,
};
use serde_json::{Value, json};
type Result = std::result::Result<(), Box<dyn std::error::Error>>;

#[test]
fn shared_examples() -> Result {
    let rows: Vec<Value> = serde_json::from_str(include_str!(
        "../../../spec/recurrence/vectors/examples.json"
    ))?;
    assert_eq!(rows.len(), 60);
    for row in rows {
        let rule: Rule = serde_json::from_value(row["rule"].clone())?;
        let calendar = Calendar::new(&rule)?;
        let offset = |n| add_days_to_day(&rule.start_on, n);
        for i in 0..10 {
            assert_eq!(json!(calendar.occurrence_at(i)?), row["dates"][i as usize]);
        }
        for (i, n) in [0, 1, 7].into_iter().enumerate() {
            assert_eq!(json!(calendar.period_at(n)?), row["periods"][i]);
        }
        for (i, n) in [-3, 0, 1, 28, 40, 365, 800].into_iter().enumerate() {
            assert_eq!(
                json!(calendar.last_occurrence_index_on_or_before(&offset(n)?)?),
                row["rank"][i]
            );
        }
        assert_eq!(
            json!(calendar.next_occurrences(&offset(800)?, 6)?),
            row["preview"]
        );
        assert_eq!(
            json!(calendar.occurrences_between(&offset(354)?, &offset(380)?)?),
            row["span"]
        );
    }
    Ok(())
}

#[test]
fn calendar_boundaries() -> Result {
    let mut rule: Rule =
        serde_json::from_value(json!({"frequency":"DAILY","startOn":"0001-01-01"}))?;
    let daily = Calendar::new(&rule)?;
    assert!(!is_real_day("0000-01-01"));
    assert!(!is_real_day("2100-02-29"));
    assert!(is_real_day("2400-02-29"));
    assert_eq!(add_days_to_day("0099-12-31", 1)?, "0100-01-01");
    assert_eq!(add_months_to_day("0004-03-31", -1)?, "0004-02-29");
    assert_eq!(days_between("0001-01-02", "0001-01-01")?, -1);
    assert_eq!(daily.next_occurrences("9999-12-30", 2)?, ["9999-12-31"]);
    assert_eq!(daily.occurrence_at(-1)?, None);
    assert_eq!(
        daily.occurrence_at(i64::MAX),
        Err(RecurrenceError::InvalidCount)
    );
    assert_eq!(
        add_days_to_day("0001-01-01", -1),
        Err(RecurrenceError::OutOfRange)
    );
    assert_eq!(
        add_months_to_day("9999-12-31", 1),
        Err(RecurrenceError::OutOfRange)
    );
    assert_eq!(daily.period_at(-1), Err(RecurrenceError::InvalidCount));
    assert_eq!(
        daily.next_occurrences("2000-01-01", -1),
        Err(RecurrenceError::InvalidCount)
    );
    let end = add_days_to_day(&rule.start_on, MAX_PREVIEW as i64)?;
    assert_eq!(
        daily.occurrences_between(&rule.start_on, &end),
        Err(RecurrenceError::PreviewLimit)
    );
    assert_eq!(
        daily.iterate(&rule.start_on, &end)?.count(),
        MAX_PREVIEW + 1
    );
    rule.interval = Some(0);
    assert_eq!(
        Calendar::new(&rule).err(),
        Some(RecurrenceError::InvalidRule)
    );
    rule.interval = Some(9_007_199_254_740_991);
    assert_eq!(
        Calendar::new(&rule)?.occurrence_at(9_007_199_254_740_991)?,
        None
    );
    Ok(())
}

#[test]
fn anchored_periods_and_unbounded_rank() -> Result {
    let rule: Rule = serde_json::from_value(
        json!({"frequency":"MONTHLY","startOn":"2023-01-31","dayOfMonth":10,"interval":3,"maxOccurrences":1}),
    )?;
    let calendar = Calendar::new(&rule)?;
    assert_eq!(calendar.occurrence_at(0)?.as_deref(), Some("2023-04-10"));
    assert_eq!(calendar.occurrence_at(1)?, None);
    assert_eq!(
        calendar.last_occurrence_index_on_or_before("2023-04-09")?,
        -1
    );
    assert_eq!(
        calendar.last_occurrence_index_on_or_before("2023-07-10")?,
        1
    );
    assert_eq!(calendar.period_at(0)?.end_day, "2023-07-09");
    Ok(())
}

#[test]
fn full_gregorian_cycle() -> Result {
    use time::{Date, Month};
    let daily = Calendar::new(&serde_json::from_value(
        json!({"frequency":"DAILY","startOn":"2000-01-01"}),
    )?)?;
    let monthly = Calendar::new(&serde_json::from_value(
        json!({"frequency":"MONTHLY","startOn":"2000-01-31"}),
    )?)?;
    let mut date = Date::from_calendar_date(2000, Month::January, 1)?;
    for i in 0..146_097 {
        let day = date.to_string();
        let month = i64::from(date.year() - 2000) * 12 + i64::from(date.month() as u8) - 1;
        let next = date.next_day().ok_or("missing successor")?;
        assert_eq!(daily.occurrence_at(i)?.as_deref(), Some(day.as_str()));
        assert_eq!(daily.last_occurrence_index_on_or_before(&day)?, i);
        assert_eq!(
            monthly.last_occurrence_index_on_or_before(&day)?,
            month - i64::from(next.day() != 1)
        );
        if next.day() == 1 {
            assert_eq!(monthly.occurrence_at(month)?.as_deref(), Some(day.as_str()));
        }
        date = next;
    }
    assert_eq!(date.to_string(), "2400-01-01");
    Ok(())
}
