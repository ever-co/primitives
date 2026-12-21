// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

mod model;
pub use model::*;

use serde_json::Value;
use std::{collections::BTreeMap, fmt};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BulkError {
    InvalidLimits,
    InvalidRequest,
    ItemsRequired,
    LimitExceeded,
    InvalidMode,
    InvalidAtomic,
    InvalidDryRun,
}

impl BulkError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidLimits => "BULK_INVALID_LIMITS",
            Self::InvalidRequest => "BULK_INVALID_REQUEST",
            Self::ItemsRequired => "BULK_ITEMS_REQUIRED",
            Self::LimitExceeded => "BULK_LIMIT_EXCEEDED",
            Self::InvalidMode => "BULK_INVALID_MODE",
            Self::InvalidAtomic => "BULK_INVALID_ATOMIC",
            Self::InvalidDryRun => "BULK_INVALID_DRY_RUN",
        }
    }
}

impl fmt::Display for BulkError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for BulkError {}

struct Policy<'a> {
    cap: usize,
    required: BTreeMap<BulkOperation, Vec<&'a str>>,
}

fn policy(limits: &Value) -> Result<Policy<'_>, BulkError> {
    use BulkError::InvalidLimits;
    let limits = limits.as_object().ok_or(InvalidLimits)?;
    let cap = match limits.get("cap") {
        None => 500,
        Some(value) => {
            let count = value.as_f64().ok_or(InvalidLimits)?;
            if count.fract() != 0.0 || !(1.0..=f64::from(i32::MAX)).contains(&count) {
                return Err(InvalidLimits);
            }
            count as usize
        }
    };
    let mut required = BTreeMap::from([
        (BulkOperation::Update, vec!["id"]),
        (BulkOperation::Delete, vec!["id"]),
    ]);
    if let Some(value) = limits.get("required") {
        for (key, names) in value.as_object().ok_or(InvalidLimits)? {
            let op = BulkOperation::parse(key).ok_or(InvalidLimits)?;
            let mut fields = Vec::new();
            for name in names.as_array().ok_or(InvalidLimits)? {
                fields.push(
                    name.as_str()
                        .filter(|s| !s.is_empty())
                        .ok_or(InvalidLimits)?,
                );
            }
            required.insert(op, fields);
        }
    }
    Ok(Policy { cap, required })
}

fn inspect(item: &Value, index: usize, policy: &Policy<'_>) -> Result<PendingItem, BulkIssue> {
    let Some(row) = item.as_object() else {
        return Err(BulkIssue {
            index,
            reason: Reason::InvalidItem,
            field: None,
        });
    };
    let operation = match row.get("op") {
        None => BulkOperation::Upsert,
        Some(value) => value
            .as_str()
            .and_then(BulkOperation::parse)
            .ok_or_else(|| BulkIssue {
                index,
                reason: Reason::InvalidOperation,
                field: Some("op".into()),
            })?,
    };
    if let Some(fields) = policy.required.get(&operation) {
        for &key in fields {
            if row.get(key).is_none_or(Value::is_null) {
                return Err(BulkIssue {
                    index,
                    reason: Reason::MissingField,
                    field: Some(key.into()),
                });
            }
        }
    }
    Ok(PendingItem { index, operation })
}

/// Plan a decoded request using a separate host policy. Pass an empty object for default limits.
pub fn plan_bulk(request: &Value, limits: &Value) -> Result<BulkPlan, BulkError> {
    let policy = policy(limits)?;
    let row = request.as_object().ok_or(BulkError::InvalidRequest)?;
    let items = row
        .get("items")
        .and_then(Value::as_array)
        .filter(|a| !a.is_empty())
        .ok_or(BulkError::ItemsRequired)?;
    if items.len() > policy.cap {
        return Err(BulkError::LimitExceeded);
    }
    let mode = match row.get("mode") {
        None => Mode::Upsert,
        Some(value) => match value.as_str() {
            Some("upsert") => Mode::Upsert,
            Some("replace") => Mode::Replace,
            _ => return Err(BulkError::InvalidMode),
        },
    };
    let flag = |name: &str, error| match row.get(name) {
        None => Ok(false),
        Some(value) => value.as_bool().ok_or(error),
    };
    let atomic = flag("atomic", BulkError::InvalidAtomic)?;
    let dry_run = flag("dryRun", BulkError::InvalidDryRun)?;
    let mut pending = Vec::new();
    let mut issues = Vec::new();
    for (index, item) in items.iter().enumerate() {
        match inspect(item, index, &policy) {
            Ok(entry) => pending.push(entry),
            Err(issue) => issues.push(issue),
        }
    }
    let strategy = if pending.is_empty() || (atomic && !issues.is_empty()) {
        pending.clear();
        Strategy::Refuse
    } else if dry_run {
        Strategy::Preview
    } else if atomic {
        Strategy::Atomic
    } else {
        Strategy::Individual
    };
    Ok(BulkPlan {
        mode,
        atomic,
        dry_run,
        total: items.len(),
        strategy,
        pending,
        issues,
    })
}
