// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use serde::{Deserialize, Serialize};
use std::fmt;

const LAST_MS: i64 = 8_640_000_000_000_000;
const MAX_COUNT: i64 = 9_007_199_254_740_991;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CouponTerms {
    pub linked: bool,
    pub active: bool,
    /// Inclusive opening time in epoch milliseconds.
    pub starts_at: Option<i64>,
    /// Exclusive closing time in epoch milliseconds.
    pub ends_at: Option<i64>,
    pub usage_count: i64,
    /// Zero blocks all uses.
    pub usage_limit: Option<i64>,
    /// Zero skips the customer check.
    pub per_customer_limit: Option<i64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CustomerUsage {
    Anonymous,
    Pending,
    /// Counted uses for this coupon and customer.
    #[serde(untagged)]
    Count(i64),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CouponDecision {
    Eligible,
    NeedsCustomerCount,
    CouponInvalid,
    CouponNotLinked,
    CouponInactive,
    CouponExpired,
    CouponLimitExceeded,
    CouponCustomerLimitExceeded,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CouponInputError;

impl CouponInputError {
    pub const fn code(self) -> &'static str {
        "COUPON_ELIGIBILITY_INVALID_INPUT"
    }
}

impl fmt::Display for CouponInputError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for CouponInputError {}

fn instant(ms: i64) -> bool {
    (-LAST_MS..=LAST_MS).contains(&ms)
}

fn count(value: i64) -> bool {
    (0..=MAX_COUNT).contains(&value)
}

/// Check one snapshot. On NeedsCustomerCount, read usage and retry at the same instant.
pub fn coupon_eligibility(
    coupon: Option<&CouponTerms>,
    at: i64,
    customer: CustomerUsage,
) -> Result<CouponDecision, CouponInputError> {
    use CouponDecision::*;
    if !instant(at) || matches!(customer, CustomerUsage::Count(n) if !count(n)) {
        return Err(CouponInputError);
    }
    let Some(c) = coupon else {
        return Ok(CouponInvalid);
    };
    if !count(c.usage_count)
        || !c.usage_limit.is_none_or(count)
        || !c.per_customer_limit.is_none_or(count)
        || !c.starts_at.is_none_or(instant)
        || !c.ends_at.is_none_or(instant)
    {
        return Err(CouponInputError);
    }
    if !c.linked {
        return Ok(CouponNotLinked);
    }
    if !c.active {
        return Ok(CouponInactive);
    }
    if c.starts_at.is_some_and(|start| at < start) || c.ends_at.is_some_and(|end| at >= end) {
        return Ok(CouponExpired);
    }
    if c.usage_limit.is_some_and(|limit| c.usage_count >= limit) {
        return Ok(CouponLimitExceeded);
    }
    Ok(match (c.per_customer_limit, customer) {
        (None | Some(0), _) | (_, CustomerUsage::Anonymous) => Eligible,
        (_, CustomerUsage::Pending) => NeedsCustomerCount,
        (Some(limit), CustomerUsage::Count(used)) if used >= limit => CouponCustomerLimitExceeded,
        _ => Eligible,
    })
}
