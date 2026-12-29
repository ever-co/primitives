// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
pub struct StockLayerPlan {
    /// Quantities taken from the consumed prefix of the caller's ordered layers.
    pub picks: Vec<String>,
    /// Part of the request still to be covered.
    pub uncovered: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StockLayerError;

impl StockLayerError {
    pub const fn code(self) -> &'static str {
        "STOCK_LAYERS_INVALID_INPUT"
    }
}

impl fmt::Display for StockLayerError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for StockLayerError {}

const SCALE: u128 = 1_000_000;

fn millionths(value: &str) -> Result<u128, StockLayerError> {
    let (whole, fraction) = match value.split_once('.') {
        Some((_, "")) => return Err(StockLayerError),
        Some(pair) => pair,
        None => (value, ""),
    };
    if whole.is_empty()
        || whole.len() > 14
        || fraction.len() > 6
        || (whole.len() > 1 && whole.starts_with('0'))
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return Err(StockLayerError);
    }
    // A single quantity has at most twenty digits in millionths. Never sum all layers.
    let mut count = 0u128;
    for digit in whole.bytes().chain(fraction.bytes()) {
        count = count * 10 + u128::from(digit - b'0');
    }
    if count == 0 {
        return Err(StockLayerError);
    }
    Ok(count * 10u128.pow(6 - fraction.len() as u32))
}

fn decimal(count: u128) -> String {
    let (whole, fraction) = (count / SCALE, count % SCALE);
    if fraction == 0 {
        return whole.to_string();
    }
    format!("{whole}.{fraction:06}")
        .trim_end_matches('0')
        .to_owned()
}

/// Plan one outbound movement. Supply open quantities in the order to consume.
pub fn pick_stock_layers(
    requested: &str,
    available: &[String],
) -> Result<StockLayerPlan, StockLayerError> {
    let mut left = millionths(requested)?;
    let mut picks = Vec::new();
    for layer in available {
        let capacity = millionths(layer)?;
        if left > 0 {
            let take = left.min(capacity);
            picks.push(decimal(take));
            left -= take;
        }
    }
    Ok(StockLayerPlan {
        picks,
        uncovered: decimal(left),
    })
}
