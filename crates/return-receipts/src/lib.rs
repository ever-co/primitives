// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

mod model;
pub use model::*;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReceiptError {
    InvalidInput,
    DuplicateLine,
    UnknownLine,
    EmptyDelivery,
    QuantityExceeded,
}

impl ReceiptError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => "RETURN_INVALID_INPUT",
            Self::DuplicateLine => "RETURN_DUPLICATE_LINE",
            Self::UnknownLine => "RETURN_UNKNOWN_LINE",
            Self::EmptyDelivery => "RETURN_EMPTY_DELIVERY",
            Self::QuantityExceeded => "RETURN_QUANTITY_EXCEEDED",
        }
    }
}

impl fmt::Display for ReceiptError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for ReceiptError {}

const SCALE: u128 = 1_000_000;

fn units(text: &str) -> Result<u128, ReceiptError> {
    use ReceiptError::InvalidInput;
    if text.is_empty() || text.len() > 21 {
        return Err(InvalidInput);
    }
    let (whole, fraction) = match text.split_once('.') {
        Some((_, "")) => return Err(InvalidInput),
        Some(pair) => pair,
        None => (text, ""),
    };
    if whole.is_empty()
        || whole.len() > 14
        || (whole.len() > 1 && whole.starts_with('0'))
        || fraction.len() > 6
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return Err(InvalidInput);
    }
    let digits = whole
        .bytes()
        .chain(fraction.bytes())
        .fold(0u128, |n, b| n * 10 + u128::from(b - b'0'));
    Ok(digits * 10u128.pow(6 - fraction.len() as u32))
}

fn decimal(n: u128) -> String {
    format!("{}.{:06}", n / SCALE, n % SCALE)
}

/// Plan line updates in delivery order and include the whole return in both totals.
pub fn plan_return_receipt(input: &ReturnReceiptInput) -> Result<ReturnReceiptPlan, ReceiptError> {
    use ReceiptError::*;
    if input.lines.is_empty() || input.deliveries.is_empty() {
        return Err(InvalidInput);
    }
    let mut snapshot = BTreeMap::new();
    let mut requested = 0u128;
    let mut accounted = 0u128;
    for line in &input.lines {
        if line.id.is_empty() {
            return Err(InvalidInput);
        }
        if snapshot.contains_key(&line.id) {
            return Err(DuplicateLine);
        }
        let limit = units(&line.requested)?;
        if limit == 0 {
            return Err(InvalidInput);
        }
        let received = units(&line.received)?;
        let damaged = units(&line.damaged)?;
        if received + damaged > limit {
            return Err(QuantityExceeded);
        }
        snapshot.insert(&line.id, (limit, received, damaged));
        requested = requested.checked_add(limit).ok_or(InvalidInput)?;
        accounted += received + damaged;
    }

    let mut updates = Vec::new();
    let mut seen = BTreeSet::new();
    for row in &input.deliveries {
        if row.id.is_empty() {
            return Err(InvalidInput);
        }
        if !seen.insert(&row.id) {
            return Err(DuplicateLine);
        }
        let &(limit, previous, prior_damage) = snapshot.get(&row.id).ok_or(UnknownLine)?;
        let sound = units(&row.received)?;
        let broken = units(&row.damaged)?;
        if sound + broken == 0 {
            return Err(EmptyDelivery);
        }
        let received = previous + sound;
        let damaged = prior_damage + broken;
        if received + damaged > limit {
            return Err(QuantityExceeded);
        }
        // Each delivery references a distinct request, so accounted remains bounded by requested.
        accounted += sound + broken;
        updates.push(ReceiptUpdate {
            id: row.id.clone(),
            received: decimal(received),
            damaged: decimal(damaged),
            outstanding: decimal(limit - received - damaged),
        });
    }
    Ok(ReturnReceiptPlan {
        updates,
        accounted: decimal(accounted),
        outstanding: decimal(requested - accounted),
    })
}
