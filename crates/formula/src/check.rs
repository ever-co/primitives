// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::parser::{Expr, Node};
use crate::signature::{binary_type, signature};
use crate::{Catalogue, Formula, Span, parse};
use serde::Serialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

/// Record identity is shared by cloning a schema. Similar-looking records are distinct types.
#[derive(Clone, Debug)]
pub enum Type {
    Number,
    Text,
    Boolean,
    Date,
    Datetime,
    Duration,
    Null,
    List(Box<Type>),
    Record(Arc<BTreeMap<String, Type>>),
}

impl PartialEq for Type {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Record(a), Self::Record(b)) => Arc::ptr_eq(a, b),
            (Self::List(a), Self::List(b)) => a == b,
            _ => std::mem::discriminant(self) == std::mem::discriminant(other),
        }
    }
}
impl Eq for Type {}

impl Type {
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Number => "number",
            Self::Text => "text",
            Self::Boolean => "boolean",
            Self::Date => "date",
            Self::Datetime => "datetime",
            Self::Duration => "duration",
            Self::Null => "null",
            Self::List(_) => "list",
            Self::Record(_) => "record",
        }
    }

    /// Read a JSON schema. Hosts can also construct types directly to reuse record identities.
    #[must_use]
    pub fn from_schema(value: &Value) -> Option<Self> {
        fn read(value: &Value, depth: usize) -> Option<Type> {
            if depth > 32 {
                return None;
            }
            Some(match value.get("kind")?.as_str()? {
                "number" => Type::Number,
                "text" => Type::Text,
                "boolean" => Type::Boolean,
                "date" => Type::Date,
                "datetime" => Type::Datetime,
                "duration" => Type::Duration,
                "null" => Type::Null,
                "list" => Type::List(Box::new(read(value.get("element")?, depth + 1)?)),
                "record" => {
                    let fields = value.get("fields")?.as_object()?;
                    let entries = fields
                        .iter()
                        .map(|(key, item)| Some((key.clone(), read(item, depth + 1)?)))
                        .collect::<Option<BTreeMap<_, _>>>()?;
                    Type::Record(Arc::new(entries))
                }
                _ => return None,
            })
        }
        read(value, 0)
    }
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: &'static str,
    pub position: Span,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}
impl Diagnostic {
    pub(crate) fn new(code: &'static str, position: Span) -> Self {
        Self {
            code,
            position,
            path: None,
        }
    }
}

/// A checked formula owns its schema, so evaluation never swaps the types of its fields.
#[derive(Debug)]
pub struct Checked {
    pub(crate) tree: Formula,
    pub(crate) schema: Type,
    pub(crate) types: Vec<Type>,
    pub(crate) functions: Catalogue,
    references: Vec<String>,
}

impl Checked {
    #[must_use]
    pub fn result_type(&self) -> &Type {
        &self.types[self.tree.root]
    }
    #[must_use]
    pub fn references(&self) -> &[String] {
        &self.references
    }
    #[must_use]
    pub fn schema(&self) -> &Type {
        &self.schema
    }
}

fn path_type(schema: &Type, segments: &[String], position: Span) -> Result<Type, Diagnostic> {
    let mut current = schema;
    let mut projected = false;
    for (index, segment) in segments.iter().enumerate() {
        let fail = |code| Diagnostic {
            code,
            position,
            path: Some(segments[..=index].join(".")),
        };
        if let Type::List(inner) = current {
            if projected {
                return Err(fail("TYPE_MISMATCH"));
            }
            current = inner;
            projected = true;
        }
        let Type::Record(fields) = current else {
            return Err(fail("UNKNOWN_FIELD"));
        };
        current = fields.get(segment).ok_or_else(|| fail("UNKNOWN_FIELD"))?;
        if projected && matches!(current, Type::List(_)) {
            return Err(fail("TYPE_MISMATCH"));
        }
    }
    Ok(if projected {
        Type::List(Box::new(current.clone()))
    } else {
        current.clone()
    })
}

fn infer(
    node: &Node,
    nodes: &[Node],
    known: &[Option<Type>],
    schema: &Type,
    functions: &Catalogue,
) -> Result<Option<Type>, Diagnostic> {
    let mismatch = |position| Diagnostic::new("TYPE_MISMATCH", position);
    let pos = node.position;
    Ok(Some(match &node.kind {
        Expr::Null => Type::Null,
        Expr::Number(..) => Type::Number,
        Expr::Boolean(_) => Type::Boolean,
        Expr::Text(_) => Type::Text,
        Expr::Path(segments) => path_type(schema, segments, pos)?,
        Expr::Unary(op, id) => {
            let Some(t) = &known[*id] else {
                return Ok(None);
            };
            match (op.as_str(), t) {
                ("not", Type::Boolean | Type::Null) => Type::Boolean,
                ("-", Type::Number | Type::Duration | Type::Null) => t.clone(),
                _ => return Err(mismatch(pos)),
            }
        }
        Expr::Binary(op, l, r) => {
            let (Some(left), Some(right)) = (&known[*l], &known[*r]) else {
                return Ok(None);
            };
            binary_type(op, left, right).map_err(|at| {
                mismatch(match at {
                    Some(0) => nodes[*l].position,
                    Some(1) => nodes[*r].position,
                    _ => pos,
                })
            })?
        }
        Expr::Call(name, args) => {
            let incomplete = args.iter().any(|&i| known[i].is_none());
            let types: Vec<_> = args
                .iter()
                .map(|&i| known[i].clone().unwrap_or(Type::Null))
                .collect();
            let result = if let Some(function) = functions.get(name) {
                if !function.arity().contains(&args.len()) {
                    return Err(Diagnostic::new("ARGUMENT_COUNT", pos));
                }
                if incomplete {
                    return Ok(None);
                }
                function
                    .result_type(&types)
                    .map_err(|at| ("TYPE_MISMATCH", at))
            } else {
                signature(name, &types)
            };
            match result {
                Err(("TYPE_MISMATCH", _)) | Ok(_) if incomplete => return Ok(None),
                Ok(t) => t,
                Err((code, index)) => {
                    return Err(Diagnostic::new(
                        code,
                        index
                            .and_then(|i| args.get(i))
                            .map_or(pos, |&i| nodes[i].position),
                    ));
                }
            }
        }
    }))
}

/// Collect independent diagnostics in source order. Every branch is checked, including lazy ones.
pub fn compile(source: &str, schema: &Type) -> Result<Checked, Vec<Diagnostic>> {
    compile_with(source, schema, &Catalogue::default())
}

/// Keep the same immutable catalogue for type checking and evaluation.
pub fn compile_with(
    source: &str,
    schema: &Type,
    functions: &Catalogue,
) -> Result<Checked, Vec<Diagnostic>> {
    let tree = parse(source).map_err(|e| vec![Diagnostic::new(e.code, e.position)])?;
    let mut errors = Vec::new();
    let mut known = Vec::with_capacity(tree.nodes.len());
    let mut seen = BTreeSet::new();
    let mut references = Vec::new();
    for node in &tree.nodes {
        let result = match infer(node, &tree.nodes, &known, schema, functions) {
            Ok(ty) => ty,
            Err(error) => {
                errors.push(error);
                None
            }
        };
        if let Expr::Path(segments) = &node.kind {
            let path = segments.join(".");
            if seen.insert(path.clone()) {
                references.push(path);
            }
        }
        known.push(result);
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    let types = known.into_iter().flatten().collect();
    Ok(Checked {
        tree,
        schema: schema.clone(),
        functions: functions.clone(),
        types,
        references,
    })
}
