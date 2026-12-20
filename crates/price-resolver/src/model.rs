// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use serde::Serialize;
use serde_json::Value;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BaseSource {
    List,
    Cost,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Preference {
    Currency,
    Region,
    Channel,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Base {
    pub amount: String,
    pub currency: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuleDecision {
    pub applies: bool,
    pub matched_rules: Vec<String>,
}

/// Read only data prepared for this resolution. A missing rule decision permits the candidate.
/// A missing tax preference falls through to the next attribute, including after a missing region.
pub trait Ports {
    fn base(&self, _candidate: &Value, _source: BaseSource) -> Option<Base> {
        None
    }
    fn rules(&self, _candidate: &Value) -> Option<RuleDecision> {
        None
    }
    fn preference(&self, _attribute: Preference, _value: &str) -> Option<bool> {
        None
    }
}

impl Ports for () {}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub candidate_id: String,
    pub code: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Computation {
    pub compute_mode: &'static str,
    pub percent: Option<String>,
    pub base_source: Option<String>,
    pub base_price_list_id: Option<String>,
    pub round_to: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedPrice {
    pub price_id: String,
    pub currency: String,
    pub amount: String,
    pub source: &'static str,
    pub price_list_id: Option<String>,
    pub base_amount: Option<String>,
    pub computation: Computation,
    pub original_amount: Option<String>,
    pub compare_at_amount: Option<String>,
    pub tax_inclusive: bool,
    pub matched_rules: Vec<String>,
    pub eliminated: Vec<Report>,
    pub notices: Vec<Report>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Resolution {
    NoPrice {
        currency: String,
        eliminated: Vec<Report>,
    },
    Resolved(Box<ResolvedPrice>),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PriceError(pub(crate) &'static str);

impl PriceError {
    pub const fn code(self) -> &'static str {
        self.0
    }
}
impl std::fmt::Display for PriceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}
impl std::error::Error for PriceError {}
impl From<ever_money::MoneyError> for PriceError {
    fn from(error: ever_money::MoneyError) -> Self {
        Self(match error {
            ever_money::MoneyError::AmountOverflow | ever_money::MoneyError::RoundingOverflow => {
                error.code()
            }
            _ => "PRICE_INVALID_DECIMAL",
        })
    }
}

pub type Result<T> = std::result::Result<T, PriceError>;
