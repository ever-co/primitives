// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_catalog_publication::{
    ChannelStatus, ListingInput, Publication, PublicationChange, PublicationError, PublicationMode,
    PublicationStatus, listing_decision, plan_publications,
};
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn text(value: &Value) -> &str {
    match value.as_str() {
        Some(s) => s,
        None => panic!("expected a string, got {value}"),
    }
}

fn rows(value: &Value) -> &[Value] {
    match value.as_array() {
        Some(items) => items,
        None => panic!("expected rows, got {value}"),
    }
}

fn stamp(value: &Value) -> Option<i64> {
    match value {
        Value::Null => None,
        n if n.is_i64() => n.as_i64(),
        _ => panic!("expected an integer timestamp or null, got {value}"),
    }
}

fn channel(row: &Value) -> Result<ChannelStatus<'_>, PublicationError> {
    Ok(ChannelStatus {
        channel_id: text(&row[0]),
        status: text(&row[1]).parse()?,
    })
}

fn run(row: &Value) -> Result<Value, PublicationError> {
    if let Some(input) = row.get("listing") {
        assert!(input[0].is_boolean() && input[1].is_boolean());
        let product = rows(&input[3])
            .iter()
            .map(channel)
            .collect::<Result<Vec<_>, _>>()?;
        let variant = rows(&input[4])
            .iter()
            .map(channel)
            .collect::<Result<Vec<_>, _>>()?;
        let outcome = listing_decision(ListingInput {
            enabled: input[0] == true,
            lifecycle_active: input[1] == true,
            channel_id: text(&input[2]),
            product: &product,
            variant: &variant,
        })?;
        return Ok(json!(outcome.as_str()));
    }
    let input = &row["plan"];
    let mode = text(&input[0]).parse()?;
    let now = match input[1].as_i64() {
        Some(n) => n,
        None => panic!("missing timestamp"),
    };
    let mut current = Vec::new();
    for entry in rows(&input[2]) {
        assert_eq!(rows(entry).len(), 4);
        current.push(Publication {
            channel: channel(entry)?,
            published_at: stamp(&entry[2]),
            unpublished_at: stamp(&entry[3]),
        });
    }
    let mut changes = Vec::new();
    for entry in rows(&input[3]) {
        changes.push(PublicationChange {
            channel: channel(entry)?,
            first_published_at: stamp(&entry[2]),
        });
    }
    let plan = plan_publications(&current, &changes, mode, now)?;
    let updates: Vec<_> = plan
        .upserts
        .iter()
        .map(|r| {
            json!([
                r.channel.channel_id,
                r.channel.status.as_str(),
                r.published_at,
                r.unpublished_at
            ])
        })
        .collect();
    Ok(json!([updates, plan.removed]))
}

#[test]
fn shared_examples() -> Result<(), Box<dyn std::error::Error>> {
    let cases: Vec<Value> = serde_json::from_str(include_str!(
        "../../../spec/catalog-publication/vectors/publication.json"
    ))?;
    assert_eq!(cases.len(), 59);
    let mut seen = BTreeSet::new();
    for case in &cases {
        let id = text(&case["id"]);
        assert!(seen.insert(id));
        let result = match run(case) {
            Ok(value) => value,
            Err(error) => json!(error.code()),
        };
        assert_eq!(result, case["expected"], "{id}");
    }
    Ok(())
}

#[test]
fn a_withdrawal_survives_reactivation_without_changing_the_first_stamp()
-> Result<(), PublicationError> {
    let active = PublicationChange {
        channel: ChannelStatus {
            channel_id: "web",
            status: PublicationStatus::Active,
        },
        first_published_at: None,
    };
    let archived = PublicationChange {
        channel: ChannelStatus {
            status: PublicationStatus::Archived,
            ..active.channel
        },
        ..active
    };
    let initial = plan_publications(&[], &[active], PublicationMode::Patch, 0)?;
    assert_eq!(
        plan_publications(
            &initial.upserts,
            &[archived, active],
            PublicationMode::Replace,
            1
        ),
        Err(PublicationError::DuplicateChannel)
    );
    let withdrawn = plan_publications(&initial.upserts, &[archived], PublicationMode::Patch, 2)?;
    assert_eq!(withdrawn.upserts[0].unpublished_at, Some(2));
    let again = plan_publications(&withdrawn.upserts, &[active], PublicationMode::Patch, 3)?;
    assert_eq!(initial, again);
    Ok(())
}
