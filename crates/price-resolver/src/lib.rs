// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

mod bounds;
mod model;
mod request;
mod resolve;

pub use bounds::{
    minimum_price_for_margin, periods_overlap, tier_contains, tier_overlaps, window_contains,
};
pub use model::*;
pub use resolve::{MAX_BASE_LIST_DEPTH, resolve_price};
