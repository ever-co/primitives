// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::{Diagnostic, Span, Type, calendar, number};
use ever_money::Decimal;
use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Val {
    Number(Decimal),
    Duration(Decimal),
    Date(i32),
    Datetime(i64),
    Text(String),
    Boolean(bool),
    List(Vec<Val>),
    Record(Value),
    Null,
}

impl Val {
    pub fn to_plain(&self) -> Result<Value, &'static str> {
        Ok(match self {
            Self::Null => Value::Null,
            Self::Record(fields) => fields.clone(),
            Self::Boolean(b) => Value::Bool(*b),
            Self::List(items) => {
                Value::Array(items.iter().map(Self::to_plain).collect::<Result<_, _>>()?)
            }
            other => Value::String(other.as_text()?),
        })
    }

    pub(crate) fn as_text(&self) -> Result<String, &'static str> {
        Ok(match self {
            Self::Number(n) | Self::Duration(n) => n.normalized().to_string(),
            Self::Date(n) => calendar::date_text(*n)?,
            Self::Datetime(ms) => calendar::instant_text(*ms)?,
            Self::Boolean(b) => b.to_string(),
            Self::Text(s) => s.clone(),
            Self::Null => String::new(),
            _ => return Err("TYPE_MISMATCH"),
        })
    }
}

/// A host can give several formulas a single allowance. Failed charges exhaust it too.
#[derive(Clone, Debug)]
pub struct Budget {
    limit: usize,
    used: usize,
}
impl Default for Budget {
    fn default() -> Self {
        Self::new(10_000)
    }
}
impl Budget {
    #[must_use]
    pub fn new(limit: usize) -> Self {
        Self { limit, used: 0 }
    }
    #[must_use]
    pub fn used(&self) -> usize {
        self.used
    }
    pub fn spend(&mut self, steps: usize) -> Result<(), &'static str> {
        let exceeded = steps > self.limit.saturating_sub(self.used) || self.used > self.limit;
        self.used = self.used.saturating_add(steps);
        if exceeded {
            Err("STEP_BUDGET_EXCEEDED")
        } else {
            Ok(())
        }
    }

    pub(crate) fn text(&mut self, units: usize) -> Result<(), &'static str> {
        self.spend(units / 1000)
    }
}

pub(crate) fn length(s: &str) -> usize {
    s.encode_utf16().count()
}
pub(crate) fn checked_text(s: String) -> Result<Val, &'static str> {
    if length(&s) > 65_536 {
        return Err("TEXT_TOO_LONG");
    }
    Ok(Val::Text(s))
}
const INVALID: &str = "INVALID_FIELD_VALUE";
fn field(ty: &Type, raw: &Value, budget: &mut Budget) -> Result<Val, &'static str> {
    if raw.is_null() {
        return Ok(Val::Null);
    }
    Ok(match ty {
        Type::Number | Type::Duration => {
            let mut buf = ryu_js::Buffer::new();
            let text = match raw {
                Value::String(s) => s,
                Value::Number(n) => {
                    buf.format_finite(n.as_f64().filter(|n| n.is_finite()).ok_or(INVALID)?)
                }
                _ => return Err(INVALID),
            };
            let n = number::parse(text).ok_or(INVALID)?;
            if *ty == Type::Number {
                Val::Number(n)
            } else {
                Val::Duration(n)
            }
        }
        Type::Text => {
            let s = raw.as_str().ok_or(INVALID)?;
            if length(s) > 65_536 {
                return Err("TEXT_TOO_LONG");
            }
            Val::Text(s.to_owned())
        }
        Type::Boolean => Val::Boolean(match raw {
            Value::Bool(v) => *v,
            Value::Number(n) if n.as_f64() == Some(0.0) => false,
            Value::Number(n) if n.as_f64() == Some(1.0) => true,
            Value::String(s) => match s.as_str() {
                "TRUE" | "true" | "1" => true,
                "FALSE" | "false" | "0" => false,
                _ => return Err(INVALID),
            },
            _ => return Err(INVALID),
        }),
        Type::Date => Val::Date(raw.as_str().and_then(calendar::parse_date).ok_or(INVALID)?),
        Type::Datetime => {
            let ms = match raw {
                Value::String(s) => calendar::parse_datetime(s),
                Value::Number(n) => n
                    .as_f64()
                    .filter(|v| v.fract() == 0.0)
                    .map(|v| v as i64)
                    .filter(|v| (calendar::FIRST..=calendar::LAST).contains(v)),
                _ => None,
            };
            Val::Datetime(ms.ok_or(INVALID)?)
        }
        Type::List(inner) => {
            let items = raw.as_array().ok_or(INVALID)?;
            budget.spend(items.len())?;
            Val::List(
                items
                    .iter()
                    .map(|item| field(inner, item, budget))
                    .collect::<Result<_, _>>()?,
            )
        }
        Type::Record(_) if raw.is_object() => Val::Record(raw.clone()),
        _ => return Err(INVALID),
    })
}

/// Keep borrowed field references through projections. Charge before allocating each column.
pub(crate) fn read_path(
    schema: &Type,
    record: &Value,
    segments: &[String],
    budget: &mut Budget,
    position: Span,
) -> Result<Val, Diagnostic> {
    let mut ty = schema;
    let mut raw = record;
    let mut column: Option<Vec<&Value>> = None;
    let fail = |code: &'static str, steps: usize| Diagnostic {
        code,
        position,
        path: matches!(
            code,
            "UNKNOWN_FIELD" | "INVALID_FIELD_VALUE" | "TEXT_TOO_LONG"
        )
        .then(|| segments[..steps].join(".")),
    };
    for (i, key) in segments.iter().enumerate() {
        if let Type::List(inner) = ty {
            ty = inner;
            if !raw.is_null() {
                let rows = raw.as_array().ok_or_else(|| fail(INVALID, i))?;
                budget.spend(rows.len()).map_err(|code| fail(code, i))?;
                column = Some(rows.iter().collect());
            }
        } else if let Some(items) = &column {
            budget.spend(items.len()).map_err(|code| fail(code, i))?;
        }
        let Type::Record(fields) = ty else {
            return Err(fail("UNKNOWN_FIELD", i + 1));
        };
        ty = fields
            .get(key)
            .ok_or_else(|| fail("UNKNOWN_FIELD", i + 1))?;
        fn project<'a>(item: &'a Value, key: &str) -> Option<&'a Value> {
            if item.is_null() {
                return Some(&Value::Null);
            }
            Some(item.as_object()?.get(key).unwrap_or(&Value::Null))
        }
        if let Some(items) = &mut column {
            for item in items {
                *item = project(item, key).ok_or_else(|| fail(INVALID, i))?;
            }
        } else {
            raw = project(raw, key).ok_or_else(|| fail(INVALID, i))?;
        }
    }
    let at_end = |code| fail(code, segments.len());
    if let Some(items) = column {
        budget.spend(items.len()).map_err(at_end)?;
        return items
            .into_iter()
            .map(|v| field(ty, v, budget))
            .collect::<Result<_, _>>()
            .map(Val::List)
            .map_err(at_end);
    }
    field(ty, raw, budget).map_err(at_end)
}
