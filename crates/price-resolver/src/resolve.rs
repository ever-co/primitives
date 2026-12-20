// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::bounds::{DECIMAL, decimal, money, stored};
use crate::request::{INVALID, Request, Row, amount, currency, priority, stated};
use crate::*;
use ever_money::{Money, RoundingMode, STORAGE_SCALE, WORKING_SCALE};
use icu_collator::{Collator, CollatorBorrowed};
use icu_locale_core::locale;
use serde_json::Value;
use std::cmp::Ordering;

/// Number of price-list edges that may be followed from one candidate.
pub const MAX_BASE_LIST_DEPTH: usize = 5;

struct Resolver<'a, P> {
    request: Request<'a>,
    ports: &'a P,
    order: CollatorBorrowed<'static>,
}
struct Price<'a> {
    row: Row<'a>,
    value: Money,
    base: Option<String>,
    computation: Computation,
    rules: Vec<String>,
}
#[derive(Default)]
struct Reports {
    eliminated: Vec<Report>,
    notices: Vec<Report>,
}

fn report(row: Row<'_>, code: &'static str) -> Report {
    Report {
        candidate_id: row.id.into(),
        code,
    }
}

fn fixed() -> Computation {
    Computation {
        compute_mode: "AMOUNT",
        percent: None,
        base_source: None,
        base_price_list_id: None,
        round_to: None,
    }
}

fn is_override(list: &Value) -> bool {
    list["type"] == "OVERRIDE"
}

impl<'a, P: Ports> Resolver<'a, P> {
    fn external(&self, row: Row<'_>, source: BaseSource) -> Result<Option<Money>> {
        let currency_code = &self.request.currency;
        if source == BaseSource::Cost
            && let Some(raw) = amount(row.data, "costAmount")?
        {
            return Ok(Some(money(raw, currency_code)?));
        }
        let Some(given) = self.ports.base(row.data, source) else {
            return Ok(None);
        };
        if currency(&given.currency)? != *currency_code {
            return Err(PriceError("PRICE_BASE_CURRENCY_MISMATCH"));
        }
        let value = money(&given.amount, currency_code)?;
        if source == BaseSource::Cost && !value.amount().compare(&decimal("0")?).is_gt() {
            return Ok(None);
        }
        Ok(Some(value))
    }

    fn base(&self, row: Row<'a>, visited: &[&'a str]) -> Result<Option<Money>> {
        match stated(row.data, "baseSource") {
            Some("COST") => self.external(row, BaseSource::Cost),
            Some("LIST") => self.external(row, BaseSource::List),
            Some("PRICE_LIST") => {
                let Some(id) = stated(row.data, "basePriceListId") else {
                    return Ok(None);
                };
                if visited.len() >= MAX_BASE_LIST_DEPTH {
                    return Ok(None);
                }
                if visited.contains(&id) {
                    return Err(PriceError("PRICE_BASE_CYCLE"));
                }
                let mut path = visited.to_vec();
                path.push(id);
                // A reference uses its own competition. Its diagnostics do not leak into the outer report.
                let prices = self.prices(&path, &mut Reports::default())?;
                Ok(self.winner(&prices)?.map(|p| p.value.clone()))
            }
            _ => Err(PriceError("PRICE_BASE_SOURCE_REQUIRED")),
        }
    }

    fn price(
        &self,
        row: Row<'a>,
        visited: &[&'a str],
        reports: &mut Reports,
        rules: Vec<String>,
    ) -> Result<Option<Price<'a>>> {
        let data = row.data;
        let currency = &self.request.currency;
        if data["computeMode"] != "PERCENT_OFF" {
            let Some(raw) = amount(data, "amount")? else {
                reports
                    .eliminated
                    .push(report(row, "PRICE_BASE_UNRESOLVED"));
                return Ok(None);
            };
            if !data["percent"].is_null() {
                reports
                    .notices
                    .push(report(row, "PRICE_COMPUTE_MODE_FIELDS"));
            }
            return Ok(Some(Price {
                row,
                value: money(raw, currency)?,
                base: None,
                computation: fixed(),
                rules,
            }));
        }
        let percent = amount(data, "percent")?.ok_or(PriceError("PRICE_PERCENT_REQUIRED"))?;
        let source = stated(data, "baseSource").ok_or(PriceError("PRICE_BASE_SOURCE_REQUIRED"))?;
        let share = decimal(percent)?;
        if !share.compare(&decimal("-1000")?).is_gt() || share.compare(&decimal("1")?).is_gt() {
            reports.eliminated.push(report(row, "PRICE_PERCENT_RANGE"));
            return Ok(None);
        }
        let Some(base) = self.base(row, visited)? else {
            reports
                .eliminated
                .push(report(row, "PRICE_BASE_UNRESOLVED"));
            return Ok(None);
        };
        let derived =
            base.subtract(&base.multiply(&share, WORKING_SCALE, RoundingMode::HalfUp)?)?;
        let step = amount(data, "roundTo")?;
        let value = if let Some(raw) = step {
            let step = decimal(raw)?;
            if !step.compare(&decimal("0")?).is_gt() {
                return Err(PriceError("PRICE_ROUND_TO_INVALID"));
            }
            derived.round_to_increment(&step, RoundingMode::HalfUp)?.0
        } else {
            Money::new(
                &derived
                    .amount()
                    .rounded(STORAGE_SCALE, RoundingMode::HalfUp)?
                    .to_string(),
                currency,
            )?
        };
        if value.amount().compare(&decimal("0")?).is_lt() {
            reports.eliminated.push(report(row, "PRICE_PERCENT_RANGE"));
            return Ok(None);
        }
        let computation = Computation {
            compute_mode: "PERCENT_OFF",
            percent: Some(percent.into()),
            base_source: Some(source.into()),
            base_price_list_id: stated(data, "basePriceListId").map(String::from),
            round_to: step.map(String::from),
        };
        Ok(Some(Price {
            row,
            value,
            base: Some(stored(&base)?),
            computation,
            rules,
        }))
    }

    fn prices(&self, path: &[&'a str], reports: &mut Reports) -> Result<Vec<Price<'a>>> {
        let mut eligible = Vec::new();
        for &row in &self.request.rows {
            if let Some(&id) = path.last()
                && stated(row.data, "priceListId") != Some(id)
            {
                continue;
            }
            if let Some(reason) = self.request.exclusion(row)? {
                reports.eliminated.push(report(row, reason));
                continue;
            }
            let rules = match self.ports.rules(row.data) {
                Some(decision) if !decision.applies => {
                    reports.eliminated.push(report(row, "PRICE_RULES_REFUSED"));
                    continue;
                }
                Some(decision) => decision.matched_rules,
                None => Vec::new(),
            };
            eligible.push((row, rules));
        }
        // Eligibility reports come before derivation reports, regardless of the incoming row order.
        let mut prices = Vec::new();
        for (row, rules) in eligible {
            if let Some(price) = self.price(row, path, reports, rules)? {
                prices.push(price);
            }
        }
        Ok(prices)
    }

    fn compare(&self, a: &Price<'_>, b: &Price<'_>) -> Ordering {
        let by_list = match (a.row.list, b.row.list) {
            (Some(l), Some(r)) => is_override(r).cmp(&is_override(l)).then_with(|| {
                let (x, y) = (priority(l), priority(r));
                if x == y {
                    Ordering::Equal
                } else {
                    y.total_cmp(&x)
                }
            }),
            (None, Some(_)) => Ordering::Greater,
            (Some(_), None) => Ordering::Less,
            _ => Ordering::Equal,
        };
        by_list
            .then_with(|| a.value.amount().compare(b.value.amount()))
            .then_with(|| self.order.compare(a.row.id, b.row.id))
            .then_with(|| a.row.id.encode_utf16().cmp(b.row.id.encode_utf16()))
    }

    fn winner<'b>(&self, prices: &'b [Price<'a>]) -> Result<Option<&'b Price<'a>>> {
        let Some(first) = prices.iter().min_by(|a, b| self.compare(a, b)) else {
            return Ok(None);
        };
        if let Some(list) = first.row.list.filter(|l| is_override(l)) {
            if prices.iter().any(|other| {
                other.row.list.is_some_and(|l| {
                    is_override(l) && priority(l) == priority(list) && l["id"] != list["id"]
                })
            }) {
                return Err(PriceError("PRICE_OVERRIDE_AMBIGUOUS"));
            }
            return Ok(Some(first));
        }
        if first.row.list.is_some()
            && let Some(base) = prices
                .iter()
                .filter(|p| p.row.list.is_none())
                .min_by(|a, b| self.compare(a, b))
            && base.value.amount().compare(first.value.amount()).is_lt()
        {
            return Ok(Some(base));
        }
        Ok(Some(first))
    }

    fn tax(&self, row: Row<'_>) -> bool {
        if let Some(value) = row.data["taxInclusive"]
            .as_bool()
            .or_else(|| row.list?.get("taxInclusive")?.as_bool())
        {
            return value;
        }
        [
            (Preference::Currency, Some(self.request.currency.as_str())),
            (Preference::Region, stated(self.request.data, "regionId")),
            (
                Preference::Channel,
                stated(self.request.data, "channelCode"),
            ),
        ]
        .into_iter()
        .find_map(|(key, value)| self.ports.preference(key, value?))
        .unwrap_or(false)
    }

    fn margin(&self, price: &Price<'_>) -> Result<bool> {
        if price.row.data["minMarginPercent"].is_null() {
            return Ok(false);
        }
        let Some(cost) = self.external(price.row, BaseSource::Cost)? else {
            return Ok(false);
        };
        let margin = amount(price.row.data, "minMarginPercent")?.ok_or(DECIMAL)?;
        let floor =
            minimum_price_for_margin(&cost.amount().to_string(), margin, &self.request.currency)?;
        Ok(price.value.amount().compare(floor.amount()).is_lt())
    }

    fn finish(&self, prices: &[Price<'a>], mut reports: Reports) -> Result<Resolution> {
        let currency = self.request.currency.clone();
        let Some(price) = self.winner(prices)? else {
            return Ok(Resolution::NoPrice {
                currency,
                eliminated: reports.eliminated,
            });
        };
        let row = price.row;
        let tax_inclusive = self.tax(row);
        match self.margin(price) {
            Ok(true) => reports.notices.push(report(row, "MARGIN_BELOW_MINIMUM")),
            Err(_) => reports.notices.push(report(row, "MARGIN_UNCHECKED")),
            Ok(false) => {}
        }
        let compare_at_amount = stated(row.data, "compareAtAmount")
            .map(decimal)
            .transpose()?
            .map(|d| d.to_string());
        let resolved = ResolvedPrice {
            price_id: row.id.into(),
            amount: stored(&price.value)?,
            source: if row.list.is_some() {
                "PRICE_LIST"
            } else {
                "DEFAULT_PRICE"
            },
            price_list_id: stated(row.data, "priceListId").map(String::from),
            base_amount: price.base.clone(),
            computation: price.computation.clone(),
            original_amount: original(prices, price)?,
            compare_at_amount,
            tax_inclusive,
            matched_rules: trace(price, &self.request, tax_inclusive)?,
            currency,
            eliminated: reports.eliminated,
            notices: reports.notices,
        };
        Ok(Resolution::Resolved(Box::new(resolved)))
    }
}

// Use the cheapest override, otherwise the first surviving default in request order.
fn original(prices: &[Price<'_>], winner: &Price<'_>) -> Result<Option<String>> {
    prices
        .iter()
        .filter(|price| price.row.list.is_some_and(is_override))
        .min_by(|a, b| a.value.amount().compare(b.value.amount()))
        .or_else(|| prices.iter().find(|p| p.row.list.is_none()))
        .filter(|reference| {
            reference
                .value
                .amount()
                .compare(winner.value.amount())
                .is_gt()
        })
        .map(|p| stored(&p.value))
        .transpose()
}

fn trace(price: &Price<'_>, request: &Request<'_>, inclusive: bool) -> Result<Vec<String>> {
    let mut trace = price.rules.clone();
    let data = price.row.data;
    let list = price.row.list;
    if let Some(list) = list {
        let code = list["code"]
            .as_str()
            .or_else(|| list["id"].as_str())
            .ok_or(INVALID)?;
        trace.push(format!("price-list:{code}"));
        for (field, key) in [
            ("channelId", "channel"),
            ("regionId", "region"),
            ("customerGroupId", "customer-group"),
        ] {
            if let Some(value) = stated(list, field) {
                trace.push(format!("{key}:{value}"));
            }
        }
    }
    let low = amount(data, "minQuantity")?.map(decimal).transpose()?;
    let high = amount(data, "maxQuantity")?.map(decimal).transpose()?;
    if low.is_some() || high.is_some() {
        let low = low.map_or_else(|| "-inf".into(), |v| v.to_string());
        let high = high.map_or_else(|| "inf".into(), |v| v.to_string());
        trace.push(format!("tier:{low}..{high}"));
    }
    let window = |d: &Value| stated(d, "startsAt").is_some() || stated(d, "endsAt").is_some();
    if window(data) {
        trace.push("price-window".into());
    }
    if list.is_some_and(window) {
        trace.push("list-window".into());
    }
    trace.push(if inclusive {
        "tax-inclusive".into()
    } else {
        "tax-exclusive".into()
    });
    trace.push(format!("context:{}@{}", request.currency, request.at));
    Ok(trace)
}

/// Resolve one subject from the portable JSON request and a deterministic host. Pass `()` for no ports.
pub fn resolve_price(request: &Value, ports: &impl Ports) -> Result<Resolution> {
    let request = Request::parse(request)?;
    let order = Collator::try_new(locale!("en").into(), Default::default()).map_err(|_| INVALID)?;
    let resolver = Resolver {
        request,
        ports,
        order,
    };
    let mut reports = Reports::default();
    let prices = resolver.prices(&[], &mut reports)?;
    resolver.finish(&prices, reports)
}
