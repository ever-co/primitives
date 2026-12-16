// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::{Budget, Type, Val, calendar, number, signature, value};
use std::{collections::BTreeMap, fmt::Debug, ops::RangeInclusive, sync::Arc};

/// Request one unevaluated argument, or return the result without reading unused branches.
pub enum Step {
    Read(usize),
    Return(Val),
}

/// A trusted, deterministic function supplied by the embedding application.
/// Charge additional work to the supplied budget. Never perform I/O in a function.
pub trait Function: Send + Sync + Debug {
    fn arity(&self) -> RangeInclusive<usize>;
    /// On mismatch, identify the argument or use None for the call as a whole.
    fn result_type(&self, arguments: &[Type]) -> Result<Type, Option<usize>>;
    /// None means unevaluated. Some(Val::Null) represents an evaluated empty value.
    fn step(
        &self,
        arguments: &[Option<Val>],
        today: Option<i32>,
        budget: &mut Budget,
    ) -> Result<Step, &'static str>;
}

#[derive(Clone, Debug, Default)]
pub struct Catalogue(BTreeMap<String, Arc<dyn Function>>);
impl Catalogue {
    /// Reject ambiguous names, keywords and attempts to replace an existing function.
    pub fn register(
        &mut self,
        name: &str,
        function: impl Function + 'static,
    ) -> Result<(), &'static str> {
        let mut bytes = name.bytes();
        if !matches!(bytes.next(), Some(b'a'..=b'z' | b'_'))
            || !bytes.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
            || matches!(name, "true" | "false" | "null" | "and" | "or" | "not")
            || !matches!(
                signature::signature(name, &[]),
                Err(("UNKNOWN_FUNCTION", _))
            )
            || self.0.contains_key(name)
            || function.arity().is_empty()
        {
            return Err("INVALID_ARGUMENT");
        }
        self.0.insert(name.to_owned(), Arc::new(function));
        Ok(())
    }
    pub(crate) fn get(&self, name: &str) -> Option<&dyn Function> {
        self.0.get(name).map(AsRef::as_ref)
    }
}

/// Check an extension's output before a built-in can consume it.
pub(crate) fn fit(
    value: Val,
    ty: &Type,
    budget: &mut Budget,
    depth: usize,
) -> Result<Val, &'static str> {
    if depth > 32 {
        return Err("FUNCTION_FAILED");
    }
    Ok(match (value, ty) {
        (Val::Null, _) => Val::Null,
        (Val::Number(n), Type::Number) => Val::Number(number::fit(n)?),
        (Val::Duration(n), Type::Duration) => Val::Duration(number::fit(n)?),
        (Val::Text(s), Type::Text) => value::checked_text(s)?,
        (Val::Boolean(b), Type::Boolean) => Val::Boolean(b),
        (Val::Date(d), Type::Date) => {
            calendar::date_text(d)?;
            Val::Date(d)
        }
        (Val::Datetime(n), Type::Datetime) => {
            calendar::instant_text(n)?;
            Val::Datetime(n)
        }
        (Val::Record(fields), Type::Record(_)) if fields.is_object() => Val::Record(fields),
        (Val::List(items), Type::List(inner)) => {
            budget.spend(items.len())?;
            Val::List(
                items
                    .into_iter()
                    .map(|v| fit(v, inner, budget, depth + 1))
                    .collect::<Result<_, _>>()?,
            )
        }
        _ => return Err("FUNCTION_FAILED"),
    })
}
