// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

mod compare;
mod report;

pub use compare::{Comparison, ComparisonOptions, HowResolved, ResolvedNeed, compare_with_target};
pub use report::{
    Amount, CapabilityReport, OfferedAssets, OfferedDomain, OfferedNeed, OfferedOptions,
    OfferedPlan, OfferedServices,
};
