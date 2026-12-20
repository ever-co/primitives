// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::bounds::{DATE, DECIMAL, canonical, decimal, instant};
use crate::{PriceError, Result, tier_contains, window_contains};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) const INVALID: PriceError = PriceError("PRICE_REQUEST_INVALID");
pub(crate) fn stated<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value[key].as_str().filter(|s| !s.is_empty())
}
pub(crate) fn optional<'a>(
    value: &'a Value,
    key: &str,
    error: PriceError,
) -> Result<Option<&'a str>> {
    if value[key].is_null() {
        Ok(None)
    } else {
        value[key].as_str().map(Some).ok_or(error)
    }
}
pub(crate) fn amount<'a>(value: &'a Value, key: &str) -> Result<Option<&'a str>> {
    optional(value, key, DECIMAL)
}
pub(crate) fn currency(raw: &str) -> Result<String> {
    let s = raw
        .trim_matches(|c: char| c == '\u{feff}' || (c.is_whitespace() && c != '\u{85}'))
        .to_uppercase();
    if s.len() == 3 && s.bytes().all(|b| b.is_ascii_uppercase()) {
        Ok(s)
    } else {
        Err(PriceError("PRICE_INVALID_CURRENCY"))
    }
}

fn code(raw: &Value) -> Result<String> {
    currency(raw["currency"].as_str().unwrap_or_default())
}

fn check_enum(obj: &Value, key: &str, values: &[&str]) -> Result<()> {
    if let Some(value) = optional(obj, key, INVALID)?
        && !values.contains(&value)
    {
        return Err(INVALID);
    }
    Ok(())
}

pub(crate) fn priority(list: &Value) -> f64 {
    list["priority"].as_f64().unwrap_or(0.0)
}

#[derive(Clone, Copy)]
pub(crate) struct Row<'a> {
    pub id: &'a str,
    pub data: &'a Value,
    pub list: Option<&'a Value>,
}

pub(crate) struct Request<'a> {
    pub data: &'a Value,
    pub currency: String,
    pub at: String,
    pub quantity: String,
    pub rows: Vec<Row<'a>>,
}

const STATUSES: &[&str] = &["DRAFT", "ACTIVE", "INACTIVE"];

fn lists(items: &[Value]) -> Result<BTreeMap<&str, &Value>> {
    let mut result = BTreeMap::new();
    for list in items {
        let id = stated(list, "id").ok_or(INVALID)?;
        if result.insert(id, list).is_some() {
            return Err(PriceError("PRICE_DUPLICATE_LIST"));
        }
        if !matches!(list["type"].as_str(), Some("SALE" | "OVERRIDE")) {
            return Err(INVALID);
        }
        check_enum(list, "status", STATUSES)?;
        if !list["priority"].is_null()
            && !list["priority"].as_f64().is_some_and(|p| p.fract() == 0.0)
        {
            return Err(PriceError("PRICE_INVALID_PRIORITY"));
        }
        if !list["currency"].is_null() {
            code(list)?;
        }
        for key in ["startsAt", "endsAt"] {
            if let Some(value) = stated(list, key) {
                instant(value)?;
            }
        }
    }
    Ok(result)
}

impl<'a> Request<'a> {
    pub fn parse(data: &'a Value) -> Result<Self> {
        let candidates = data["candidates"].as_array().ok_or(INVALID)?;
        let items = data["lists"].as_array().ok_or(INVALID)?;
        let quantity = match data.get("quantity") {
            None => "1".into(),
            Some(value) => decimal(value.as_str().ok_or(DECIMAL)?)?.to_string(),
        };
        let currency = code(data)?;
        let at = canonical(instant(data["at"].as_str().ok_or(DATE)?)?)?;
        let lists = lists(items)?;
        let mut seen = BTreeSet::new();
        let mut rows = Vec::with_capacity(candidates.len());
        for candidate in candidates {
            if !candidate.is_object() {
                return Err(INVALID);
            }
            let id = stated(candidate, "id").ok_or(PriceError("PRICE_CANDIDATE_ID_REQUIRED"))?;
            if !seen.insert(id) {
                return Err(PriceError("PRICE_DUPLICATE_CANDIDATE"));
            }
            code(candidate)?;
            check_enum(candidate, "status", STATUSES)?;
            check_enum(candidate, "computeMode", &["AMOUNT", "PERCENT_OFF"])?;
            check_enum(candidate, "baseSource", &["LIST", "COST", "PRICE_LIST"])?;
            let list = stated(candidate, "priceListId").and_then(|id| lists.get(id).copied());
            rows.push(Row {
                id,
                data: candidate,
                list,
            });
        }
        Ok(Self {
            data,
            currency,
            at,
            quantity,
            rows,
        })
    }

    fn in_window(&self, value: &Value) -> Result<bool> {
        window_contains(
            optional(value, "startsAt", DATE)?,
            optional(value, "endsAt", DATE)?,
            &self.at,
        )
    }

    /// The order is observable. Only the first reason for each rejected row is reported.
    pub fn exclusion(&self, row: Row<'_>) -> Result<Option<&'static str>> {
        let data = row.data;
        if code(data)? != self.currency {
            return Ok(Some("PRICE_ROW_CURRENCY_MISMATCH"));
        }
        if stated(data, "status").is_some_and(|s| s != "ACTIVE") {
            return Ok(Some("PRICE_NOT_ACTIVE"));
        }
        if !self.in_window(data)? {
            return Ok(Some("PRICE_OUT_OF_WINDOW"));
        }
        if !tier_contains(
            &self.quantity,
            amount(data, "minQuantity")?,
            amount(data, "maxQuantity")?,
        )? {
            return Ok(Some("PRICE_QUANTITY_OUT_OF_TIER"));
        }
        let requested = stated(self.data, "priceListId");
        let Some(id) = stated(data, "priceListId") else {
            return Ok(requested.map(|_| "PRICE_NOT_IN_REQUESTED_LIST"));
        };
        let Some(list) = row.list else {
            return Ok(Some("PRICE_LIST_NOT_LOADED"));
        };
        if stated(data, "scope")
            .zip(stated(list, "scope"))
            .is_some_and(|(a, b)| a != b)
        {
            return Ok(Some("PRICE_LIST_SCOPE_MISMATCH"));
        }
        if requested != Some(id) && stated(list, "status").is_some_and(|s| s != "ACTIVE") {
            return Ok(Some("PRICE_LIST_NOT_ACTIVE"));
        }
        if requested.is_some_and(|wanted| wanted != id) {
            return Ok(Some("PRICE_NOT_IN_REQUESTED_LIST"));
        }
        if !self.in_window(list)? {
            return Ok(Some("PRICE_LIST_OUT_OF_WINDOW"));
        }
        if !list["currency"].is_null() && code(list)? != self.currency {
            return Ok(Some("PRICE_LIST_CURRENCY_MISMATCH"));
        }
        for (attr, reason) in [
            ("channelId", "PRICE_CHANNEL_MISMATCH"),
            ("regionId", "PRICE_REGION_MISMATCH"),
        ] {
            if let Some(key) = stated(list, attr)
                && Some(key) != stated(self.data, attr)
            {
                return Ok(Some(reason));
            }
        }
        if let Some(id) = stated(list, "customerGroupId")
            && !self.data["customerGroupIds"]
                .as_array()
                .is_some_and(|groups| groups.iter().any(|g| g == id))
        {
            return Ok(Some("PRICE_CUSTOMER_GROUP_MISMATCH"));
        }
        Ok(None)
    }
}
