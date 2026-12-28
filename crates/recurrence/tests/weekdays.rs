// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_recurrence::{Calendar, RecurrenceError, Rule, add_days_to_day};
use serde_json::{Value, json};
type Result = std::result::Result<(), Box<dyn std::error::Error>>;

#[test]
fn shared_weekday_and_exclusion_examples() -> Result {
    let rows: Vec<Value> = serde_json::from_str(include_str!(
        "../../../spec/recurrence/vectors/weekdays.json"
    ))?;
    assert_eq!(rows.len(), 14);
    for row in rows {
        let rule: Rule = serde_json::from_value(row["rule"].clone())?;
        let cal = Calendar::new(&rule)?;
        let slots: Vec<String> = serde_json::from_value(row["slots"].clone())?;
        let visible: Vec<String> = serde_json::from_value(row["visible"].clone())?;
        assert_eq!(
            cal.occurrences_between(&rule.start_on, "9999-12-31")?,
            visible
        );
        assert_eq!(
            cal.iterate(&rule.start_on, "9999-12-31")?
                .collect::<Vec<_>>(),
            visible
        );
        assert_eq!(
            cal.next_occurrences(&rule.start_on, 8)?,
            visible
                .into_iter()
                .filter(|d| d > &rule.start_on)
                .collect::<Vec<_>>()
        );
        for (i, d) in slots.iter().enumerate() {
            assert_eq!(cal.occurrence_at(i as i64)?.as_deref(), Some(d.as_str()));
            assert_eq!(cal.last_occurrence_index_on_or_before(d)?, i as i64);
            if i > 0 {
                let period = cal.period_at(i as i64 - 1)?;
                assert_eq!(period.start_day, slots[i - 1]);
                assert_eq!(period.end_day, add_days_to_day(d, -1)?);
                assert_eq!(&period.run_day, d);
            }
        }
        assert_eq!(cal.occurrence_at(slots.len() as i64)?, None);
    }
    Ok(())
}

#[test]
fn enumerate_weekdays_across_every_week_boundary() -> Result {
    let names = [
        "SUNDAY",
        "MONDAY",
        "TUESDAY",
        "WEDNESDAY",
        "THURSDAY",
        "FRIDAY",
        "SATURDAY",
    ];
    let start = "2027-01-01"; // Friday
    let dates = (0..50)
        .map(|i| add_days_to_day(start, i))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    for (first, begin) in names.iter().enumerate() {
        for mask in 1..128 {
            let interval = mask % 4 + 1;
            let selected: Vec<_> = names
                .iter()
                .enumerate()
                .filter(|(i, _)| mask & (1 << i) != 0)
                .map(|(_, d)| d)
                .collect();
            let rule: Rule = serde_json::from_value(
                json!({"frequency":"WEEKLY","startOn":start,"interval":interval,"weekdays":selected,"startWeekOn":begin}),
            )?;
            let cal = Calendar::new(&rule)?;
            let mut week = 0;
            let mut wanted = vec![];
            for (i, d) in dates.iter().enumerate() {
                let weekday = (5 + i) % 7;
                if i > 0 && weekday == first {
                    week += 1;
                }
                if week % interval == 0 && selected.contains(&&names[weekday]) {
                    wanted.push(d.clone());
                }
            }
            assert_eq!(cal.occurrences_between(start, &dates[49])?, wanted);
            assert_eq!(
                cal.last_occurrence_index_on_or_before(&dates[49])?,
                wanted.len() as i64 - 1
            );
        }
    }
    Ok(())
}

#[test]
fn multiple_cycles_and_oversized_steps() -> Result {
    let mut rule: Rule = serde_json::from_value(
        json!({"frequency":"YEARLY","startOn":"0004-02-29","skipMissingDay":true}),
    )?;
    let cal = Calendar::new(&rule)?;
    assert_eq!(cal.occurrence_at(97)?.as_deref(), Some("0404-02-29"));
    assert_eq!(cal.occurrence_at(2423)?.as_deref(), Some("9996-02-29"));
    assert_eq!(cal.occurrence_at(2424)?, None);
    assert_eq!(cal.last_occurrence_index_on_or_before("9999-12-31")?, 2423);
    rule.interval = Some(9_007_199_254_740_991);
    let far = Calendar::new(&rule)?;
    assert_eq!(far.occurrence_at(0)?, Some(rule.start_on));
    assert_eq!(far.occurrence_at(1)?, None);
    assert_eq!(far.occurrence_at(9_007_199_254_740_991)?, None);
    Ok(())
}

#[test]
fn exclusions_preserve_limits_and_periods() -> Result {
    let rule: Rule = serde_json::from_value(
        json!({"frequency":"DAILY","startOn":"2029-01-01","skipDates":["2029-01-02","2029-01-03"],"maxOccurrences":4}),
    )?;
    let cal = Calendar::new(&rule)?;
    assert_eq!(cal.next_occurrences("2029-01-01", 2)?, ["2029-01-04"]);
    assert_eq!(cal.period_at(1)?.run_day, "2029-01-03");
    assert_eq!(cal.last_occurrence_index_on_or_before("2029-01-09")?, 8);
    Ok(())
}

#[test]
fn refuse_invalid_combinations_and_weekday_names() -> Result {
    for fields in [
        json!({"frequency":"WEEKLY","weekdays":[]}),
        json!({"frequency":"WEEKLY","weekdayOfMonth":{"weekday":"TUESDAY","position":2}}),
        json!({"weekdays":["TUESDAY"]}),
        json!({"weekdayOfMonth":{"weekday":"MONDAY","position":0}}),
        json!({"weekdayOfMonth":{"weekday":"MONDAY","position":6}}),
        json!({"dayOfMonth":1,"weekdayOfMonth":{"weekday":"MONDAY","position":1}}),
        json!({"skipDates":["2024-02-30"]}),
    ] {
        let mut row = json!({"startOn":"2024-01-01","frequency":"MONTHLY"});
        for (key, value) in fields.as_object().ok_or("expected an object")? {
            row[key] = value.clone();
        }
        let rule: Rule = serde_json::from_value(row)?;
        assert_eq!(
            Calendar::new(&rule).err(),
            Some(RecurrenceError::InvalidRule)
        );
    }
    for weekdays in [json!(["Monday"]), json!([null])] {
        assert!(
            serde_json::from_value::<Rule>(
                json!({"frequency":"WEEKLY","startOn":"2024-01-01","weekdays":weekdays})
            )
            .is_err()
        );
    }
    Ok(())
}
