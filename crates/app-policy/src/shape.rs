// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::document::{KnowsBlock, OpenBlock};
use crate::signed::PolicyReason;
use serde_json::{Map, Value};

/// The largest whole number that every reader of JSON knows exactly.
pub const LARGEST: u64 = 9_007_199_254_740_991;

/// What is wrong with a document, and where, as a JSON Pointer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Problem {
    /// `Protocol` and `FieldUnknown`: this reader is too old for the document. `Form`: anything else.
    pub reason: PolicyReason,
    pub path: String,
}

impl Problem {
    pub(crate) fn form(path: impl Into<String>) -> Self {
        Self {
            reason: PolicyReason::Form,
            path: path.into(),
        }
    }

    fn unknown(path: String) -> Self {
        Self {
            reason: PolicyReason::FieldUnknown,
            path,
        }
    }
}

type Fields = &'static [(&'static str, Shape)];

pub enum Shape {
    Check(fn(&Value) -> bool),
    Text(fn(&str) -> bool),
    Whole(u64, u64),
    List(&'static Shape),
    /// A list that has no entries yet.
    Empty,
    /// Every field of the first list, perhaps some of the second one, and no other.
    Block(Fields, Fields),
    /// One more rule for a block. It gives the place of a problem in the block.
    With(
        &'static Shape,
        fn(&Map<String, Value>) -> Option<&'static str>,
    ),
    /// A block whose fields somebody else knows.
    Open(OpenBlock, &'static Shape),
}

impl Shape {
    fn is_right(&self, value: &Value) -> bool {
        match self {
            Self::Check(is_right) => is_right(value),
            Self::Text(is_right) => value.as_str().is_some_and(is_right),
            Self::Whole(least, most) => value
                .as_u64()
                .is_some_and(|number| (*least..=*most).contains(&number)),
            Self::List(_) | Self::Empty => value.is_array(),
            Self::Block(..) | Self::With(..) | Self::Open(..) => value.is_object(),
        }
    }

    fn find(&self, value: &Value, path: &str, knows: Option<KnowsBlock>, found: &mut Vec<Problem>) {
        if !self.is_right(value) {
            found.push(Problem::form(path));
            return;
        }
        match (self, value) {
            (Self::List(entry), Value::Array(entries)) => {
                for (at, value) in entries.iter().enumerate() {
                    entry.find(value, &format!("{path}/{at}"), knows, found);
                }
            }
            (Self::Empty, Value::Array(entries)) => {
                let entries = entries.iter().enumerate();
                found.extend(entries.map(|(at, _)| Problem::unknown(format!("{path}/{at}"))));
            }
            (Self::Block(required, optional), Value::Object(block)) => {
                let is_required = std::iter::repeat_n(true, required.len());
                let is_required = is_required.chain(std::iter::repeat(false));
                let fields = required.iter().chain(*optional);
                for ((name, shape), is_required) in fields.clone().zip(is_required) {
                    let path = format!("{path}/{name}");
                    if let Some(value) = block.get(*name) {
                        shape.find(value, &path, knows, found);
                    } else if is_required {
                        found.push(Problem::form(path));
                    }
                }
                let is_known = |name: &str| fields.clone().any(|(known, _)| *known == name);
                let mut others: Vec<_> = block.keys().filter(|name| !is_known(name)).collect();
                others.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
                found.extend(others.into_iter().map(|name| {
                    let name = name.replace('~', "~0").replace('/', "~1");
                    Problem::unknown(format!("{path}/{name}"))
                }));
            }
            (Self::With(shape, rule), Value::Object(block)) => {
                shape.find(value, path, knows, found);
                if let Some(place) = rule(block) {
                    found.push(Problem::form(format!("{path}{place}")));
                }
            }
            (Self::Open(name, without), Value::Object(block)) => {
                let mut problems = Vec::new();
                without.find(value, path, knows, &mut problems);
                if !problems.is_empty() && !knows.is_some_and(|knows| knows(*name, block)) {
                    found.append(&mut problems);
                }
            }
            _ => {}
        }
    }

    /// The first thing to say. A field that nobody knows comes before everything else, because it explains
    /// the rest.
    pub fn first_problem(&self, value: &Value, knows: Option<KnowsBlock>) -> Option<Problem> {
        // A newer document may have anything.
        let protocol = value.get("protocol").and_then(Value::as_u64);
        if protocol.is_some_and(|protocol| (2..=LARGEST).contains(&protocol)) {
            return Some(Problem {
                reason: PolicyReason::Protocol,
                path: "/protocol".into(),
            });
        }
        let mut found = Vec::new();
        self.find(value, "", knows, &mut found);
        let is_unknown = |problem: &Problem| problem.reason == PolicyReason::FieldUnknown;
        let at = found.iter().position(is_unknown).unwrap_or_default();
        (!found.is_empty()).then(|| found.swap_remove(at))
    }
}
