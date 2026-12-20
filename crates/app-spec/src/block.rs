// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use serde_json::{Map, Value};

/// A field of a document after the check of its form.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Field<T> {
    Absent,
    /// It is there, but it has an issue already, so a rule must not guess what was meant.
    Wrong,
    Given(T),
}

impl<T> Field<T> {
    pub(crate) fn given(self) -> Option<T> {
        match self {
            Self::Given(value) => Some(value),
            Self::Absent | Self::Wrong => None,
        }
    }

    /// Read a field of this block. Without the block the field is absent too.
    pub(crate) fn then<U>(self, read: impl FnOnce(T) -> Field<U>) -> Field<U> {
        match self {
            Self::Given(block) => read(block),
            Self::Absent => Field::Absent,
            Self::Wrong => Field::Wrong,
        }
    }

    pub(crate) const fn is_absent(&self) -> bool {
        matches!(self, Self::Absent)
    }
}

/// A block of a document in which wrong values are null.
#[derive(Clone, Copy)]
pub(crate) struct Block<'a>(&'a Map<String, Value>);

impl<'a> Block<'a> {
    pub(crate) fn of(value: &'a Value) -> Option<Self> {
        value.as_object().map(Self)
    }

    fn read<T>(self, name: &str, read: impl FnOnce(&'a Value) -> Option<T>) -> Field<T> {
        match self.0.get(name) {
            Some(value) => read(value).map_or(Field::Wrong, Field::Given),
            None => Field::Absent,
        }
    }

    pub(crate) fn has(self, name: &str) -> bool {
        self.0.contains_key(name)
    }

    pub(crate) fn text(self, name: &str) -> Field<&'a str> {
        self.read(name, Value::as_str)
    }

    pub(crate) fn flag(self, name: &str) -> Field<bool> {
        self.read(name, Value::as_bool)
    }

    pub(crate) fn number(self, name: &str) -> Field<f64> {
        self.read(name, Value::as_f64)
    }

    /// A whole number that is not negative. The schema allows no others where this is used.
    pub(crate) fn whole(self, name: &str) -> Field<u32> {
        self.read(name, |value| value.as_f64().map(|number| number as u32))
    }

    pub(crate) fn block(self, name: &str) -> Field<Self> {
        self.read(name, Self::of)
    }

    pub(crate) fn list(self, name: &str) -> Field<&'a [Value]> {
        self.read(name, |value| value.as_array().map(Vec::as_slice))
    }

    /// The correct blocks of a block whose keys are names, in the order of the names.
    pub(crate) fn members(self, name: &str) -> Vec<(&'a str, Self)> {
        let blocks = self.block(name).given().into_iter();
        let blocks = blocks.flat_map(|blocks| blocks.0.iter());
        let mut found: Vec<_> = blocks
            .filter_map(|(name, block)| Some((name.as_str(), Self::of(block)?)))
            .collect();
        found.sort_by_key(|&(name, _)| name);
        found
    }

    /// The correct blocks of a list with their positions.
    pub(crate) fn blocks(self, name: &str) -> impl Iterator<Item = (usize, Self)> + use<'a> {
        let list = self.list(name).given().unwrap_or_default();
        let blocks = list.iter().enumerate();
        blocks.filter_map(|(at, entry)| Some((at, Self::of(entry)?)))
    }
}
