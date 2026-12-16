// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_schedule::{
    Cron, DATABASE_VERSION, DateTime, RuleHost, Schedule, ScheduleError, Timestamp, Zone,
};
use serde::Deserialize;
use sha2::{Digest, Sha256};

type Failure = Box<dyn std::error::Error>;

#[derive(Deserialize)]
struct InstantCase {
    cron: String,
    from: String,
    matches: bool,
    next: Option<String>,
}
#[derive(Deserialize)]
struct LocalCase {
    cron: String,
    from: String,
    timezone: String,
    next: String,
}
#[derive(Deserialize)]
struct Names {
    valid: Vec<String>,
    invalid: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Examples {
    utc: Vec<InstantCase>,
    invalid: Vec<String>,
    zone_names: Names,
    zoned: Vec<LocalCase>,
    pinned: Vec<LocalCase>,
}
fn examples() -> Result<Examples, Failure> {
    Ok(serde_json::from_str(include_str!(
        "../../../spec/schedule/vectors/schedules.json"
    ))?)
}
#[test]
fn shared_cron() -> Result<(), Failure> {
    let v = examples()?;
    assert_eq!(v.utc.len(), 72);
    for case in v.utc {
        let from = case.from.parse()?;
        let cron: Cron = case.cron.parse()?;
        assert_eq!(cron.matches(from), case.matches);
        let expected = case.next.as_deref().map(str::parse).transpose()?;
        assert_eq!(
            cron.next_after(from),
            expected,
            "{} from {}",
            case.cron,
            case.from
        );
        assert_eq!(Schedule::new(from).next_cron(&cron), expected);
    }
    assert_eq!(v.invalid.len(), 27);
    for text in v.invalid {
        assert_eq!(text.parse::<Cron>(), Err(ScheduleError::InvalidCron));
    }
    Ok(())
}
#[test]
fn shared_zones() -> Result<(), Failure> {
    let v = examples()?;
    assert_eq!(v.zone_names.valid.len() + v.zone_names.invalid.len(), 22);
    for name in v.zone_names.valid {
        assert!(name.parse::<Zone>().is_ok(), "{name}");
    }
    for name in v.zone_names.invalid {
        assert!(name.parse::<Zone>().is_err(), "{name}");
    }
    assert_eq!(v.zoned.len() + v.pinned.len(), 15);
    for case in v.zoned.into_iter().chain(v.pinned) {
        let plan = Schedule::new(case.from.parse()?).with_stored_zone(&case.timezone);
        assert_eq!(
            plan.next_cron(&case.cron.parse()?),
            Some(case.next.parse()?),
            "{} from {}",
            case.timezone,
            case.from
        );
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Offsets {
    version: String,
    zones: Vec<String>,
    times: Vec<i64>,
    sha256: String,
}
#[test]
fn shared_offset_digest() -> Result<(), Failure> {
    let matrix: Offsets =
        serde_json::from_str(include_str!("../../../spec/schedule/vectors/offsets.json"))?;
    assert_eq!(matrix.version, DATABASE_VERSION);
    assert_eq!((matrix.zones.len(), matrix.times.len()), (418, 24));
    let mut hash = Sha256::new();
    for name in &matrix.zones {
        let zone: Zone = name.parse()?;
        for &ms in &matrix.times {
            let at = Timestamp::from_millisecond(ms)?;
            let offset = zone.offset_millis(at);
            hash.update(format!("{name}|{ms}|{offset}\n"));
        }
    }
    use std::fmt::Write;
    let mut hex = String::new();
    for byte in hash.finalize() {
        write!(&mut hex, "{byte:02x}")?;
    }
    assert_eq!(hex, matrix.sha256);
    Ok(())
}

struct Daily {
    calls: usize,
    stalled: bool,
}
impl RuleHost for Daily {
    fn next_slot(&mut self, rule: &str, anchor: DateTime, after: DateTime) -> Option<DateTime> {
        self.calls += 1;
        assert_eq!(rule, "FREQ=DAILY");
        if self.stalled {
            return Some(after);
        }
        let today = after.date().at(anchor.hour(), anchor.minute(), 0, 0);
        if today > after {
            Some(today)
        } else {
            today.tomorrow().ok()
        }
    }
}
#[test]
fn anchor_deadline_outage_and_count() -> Result<(), Failure> {
    let mut host = Daily {
        calls: 0,
        stalled: false,
    };
    let mut plan = Schedule::new("2026-03-01T07:30:55.111Z".parse()?);
    plan.zone = "America/New_York".parse()?;
    plan.now = Some("2026-03-08T07:15:00Z".parse()?);
    let at = "2026-03-08T07:30:00Z".parse()?;
    plan.ends_at = Some(at);
    let other = "* * * * *".parse()?;
    let rule = Some("FREQ=DAILY");
    assert_eq!(plan.next_template(rule, Some(&other), &mut host), Some(at));
    plan.ends_at = Some("2026-03-08T07:29:59.999Z".parse()?);
    assert_eq!(plan.next_template(rule, Some(&other), &mut host), None);
    plan.ends_at = None;
    host.stalled = true;
    let before = host.calls;
    assert_eq!(plan.next_template(rule, Some(&other), &mut host), None);
    assert_eq!(host.calls, before + 1);
    plan.max_occurrences = Some(2);
    plan.occurred = 2;
    assert_eq!(plan.next_template(rule, None, &mut host), None);
    assert_eq!(host.calls, before + 1);
    assert_eq!(plan.next_cron(&other), None);
    Ok(())
}
#[test]
fn field_limits_and_horizon() -> Result<(), Failure> {
    let from = "2026-01-01T01:00:59Z".parse()?;
    let edge: Cron = "0 1 1 * *".parse()?;
    assert_eq!(edge.next_after(from), Some("2026-02-01T01:00:00Z".parse()?));
    let beyond: Cron = "1 1 1 2 *".parse()?;
    assert_eq!(beyond.next_after(from), None);
    let wide: Cron = "3/9007199254740991 * * * *".parse()?;
    assert_eq!(wide.next_after(from), Some("2026-01-01T01:03:00Z".parse()?));
    assert!("*".repeat(4097).parse::<Cron>().is_err());
    Ok(())
}

#[test]
fn repeated_hour_does_not_dispatch_twice() -> Result<(), Failure> {
    let mut host = Daily {
        calls: 0,
        stalled: false,
    };
    let mut plan = Schedule::new("2026-10-31T05:30:00Z".parse()?);
    plan.zone = "America/New_York".parse()?;
    let rule = Some("FREQ=DAILY");
    let early = "2026-11-01T05:30:00Z".parse()?;
    assert_eq!(plan.next_template(rule, None, &mut host), Some(early));
    plan.now = Some(early);
    let tomorrow = "2026-11-02T06:30:00Z".parse()?;
    assert_eq!(plan.next_template(rule, None, &mut host), Some(tomorrow));
    plan.now = Some("2026-11-01T06:10:00Z".parse()?);
    assert_eq!(plan.next_template(rule, None, &mut host), Some(tomorrow));
    let cron = "0 2 * * *".parse()?;
    assert_eq!(
        plan.next_template(Some(""), Some(&cron), &mut host),
        Some("2026-11-01T07:00:00Z".parse()?)
    );
    Ok(())
}
