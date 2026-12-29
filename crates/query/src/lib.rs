// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

mod fields;
mod filter;
mod offset_connection;
mod page;
mod sort;

pub use fields::{apply_projection, parse_expand, parse_fields};
pub use filter::{operators, parse_filter};
pub use offset_connection::{
    ConnectionWindow, OffsetConnection, OffsetEdge, OffsetPageInfo, connection_from_offset_page,
    encode_offset_cursor, read_cursor_offset, resolve_connection_window,
};
pub use page::{page_number_from_offset, parse_page, parse_search};
pub use sort::{format_sort_keys, parse_legacy_order, parse_sort};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fmt;

pub const MAX_QUERY_BYTES: usize = 8192;
pub const MAX_DISJUNCTIONS: usize = 256;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QueryError {
    pub code: &'static str,
    pub allowed: Vec<String>,
}

impl QueryError {
    fn new(code: &'static str) -> Self {
        Self {
            code,
            allowed: vec![],
        }
    }
    fn denied(code: &'static str, allowed: &[String]) -> Self {
        Self {
            code,
            allowed: allowed.to_vec(),
        }
    }
}

impl fmt::Display for QueryError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code)
    }
}
impl std::error::Error for QueryError {}
type Result<T> = std::result::Result<T, QueryError>;
fn invalid() -> QueryError {
    QueryError::new("VALIDATION_FAILED")
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "UPPERCASE")]
pub enum Kind {
    Id,
    String,
    Number,
    Decimal,
    Boolean,
    Date,
    Enum,
    Json,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Schema {
    pub resource: String,
    pub filterable: Option<Vec<String>>,
    pub sortable: Option<Vec<String>>,
    pub selectable: Option<Vec<String>>,
    pub expandable: Option<Vec<String>>,
    pub searchable: Option<Vec<String>>,
    pub default_sort: Option<Vec<String>>,
    pub default_page_size: Option<u32>,
    pub max_page_size: Option<u32>,
    #[serde(default)]
    pub kinds: HashMap<String, Kind>,
    #[serde(default)]
    pub total_is_approximate: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct DynamicField {
    pub kind: Kind,
    pub filterable: bool,
    pub sortable: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FieldRef {
    pub resource: String,
    pub prefix: String,
    pub key: String,
}

pub trait Resolver {
    fn resolve(&self, resource: &str, key: &str) -> Option<DynamicField>;
}

#[derive(Default)]
pub struct DynamicFields<'a> {
    bindings: HashMap<String, &'a dyn Resolver>,
}

impl<'a> DynamicFields<'a> {
    pub fn register(&mut self, prefix: &str, resolver: &'a dyn Resolver) -> Result<()> {
        if !prefix
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_lowercase)
            || !prefix.bytes().all(|b| b.is_ascii_alphanumeric())
            || self.bindings.contains_key(prefix)
        {
            return Err(invalid());
        }
        self.bindings.insert(prefix.to_owned(), resolver);
        Ok(())
    }

    pub fn remove(&mut self, prefix: &str) -> Option<&'a dyn Resolver> {
        self.bindings.remove(prefix)
    }

    #[must_use]
    pub fn get(&self, prefix: &str) -> Option<&'a dyn Resolver> {
        self.bindings.get(prefix).copied()
    }
}

#[must_use]
pub fn is_dynamic_key(key: &str) -> bool {
    key.len() <= 64
        && key.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
        && key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// Borrow only the schema and field resolvers visible in this request.
#[derive(Clone, Copy)]
pub struct Scope<'a> {
    pub schema: &'a Schema,
    pub fields: Option<&'a DynamicFields<'a>>,
}

impl<'a> Scope<'a> {
    #[must_use]
    pub fn new(schema: &'a Schema) -> Self {
        Self {
            schema,
            fields: None,
        }
    }
    fn dynamic(self, path: &str) -> Option<(FieldRef, DynamicField)> {
        let (prefix, key) = path.split_once('.')?;
        if !is_dynamic_key(key) {
            return None;
        }
        let resource = &self.schema.resource;
        let field = self.fields?.get(prefix)?.resolve(resource, key)?;
        Some((
            FieldRef {
                resource: resource.clone(),
                prefix: prefix.to_owned(),
                key: key.to_owned(),
            },
            field,
        ))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Filter {
    Condition {
        path: Vec<String>,
        op: String,
        value: Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        dynamic: Option<FieldRef>,
    },
    And {
        children: Vec<Filter>,
    },
    Or {
        children: Vec<Filter>,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Direction {
    Asc,
    Desc,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SortKey {
    pub field: String,
    pub direction: Direction,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic: Option<FieldRef>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "mode", rename_all = "UPPERCASE")]
pub enum Page {
    Offset {
        number: u16,
        limit: u16,
    },
    Cursor {
        limit: u16,
        #[serde(skip_serializing_if = "Option::is_none")]
        after: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        before: Option<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FieldSelection {
    pub paths: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Query {
    pub resource: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<Filter>,
    pub sort: Vec<SortKey>,
    pub page: Page,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<FieldSelection>,
    pub expand: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    pub with_deleted: bool,
    pub context: Value,
    pub legacy: bool,
}

impl Query {
    #[must_use]
    pub fn skip(&self) -> u32 {
        match self.page {
            Page::Offset { number, limit } => {
                u32::from(number.saturating_sub(1)) * u32::from(limit)
            }
            Page::Cursor { .. } => 0,
        }
    }
}

pub fn validate_query_string_length(text: &str) -> Result<()> {
    if text.len() > MAX_QUERY_BYTES {
        return Err(QueryError::new("VALIDATION_URI_TOO_LONG"));
    }
    Ok(())
}

fn trim(text: &str) -> &str {
    text.trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}')
}

fn object(value: &Value) -> Result<std::borrow::Cow<'_, Value>> {
    match value {
        Value::Object(_) => Ok(std::borrow::Cow::Borrowed(value)),
        Value::String(s) => {
            let v: Value = serde_json::from_str(s).map_err(|_| invalid())?;
            if !v.is_object() {
                return Err(invalid());
            }
            Ok(std::borrow::Cow::Owned(v))
        }
        _ => Err(invalid()),
    }
}

pub fn parse_query(params: &Value, scope: Scope<'_>) -> Result<Query> {
    let schema = scope.schema;
    if !params.is_object()
        || params
            .get("resource")
            .is_some_and(|v| v != &schema.resource)
    {
        return Err(invalid());
    }
    let mut sort = parse_sort(&params["sort"], scope)?;
    if sort.is_empty() {
        sort = sort::defaults(schema)?;
    }
    let filter = parse_filter(&params["filter"], scope)?;
    let page = parse_page(&params["page"], schema, &sort)?;
    let fields = parse_fields(&params["fields"], schema)?;
    let expand = parse_expand(&params["expand"], schema)?;
    let q = parse_search(&params["q"])?;
    let deleted = &params["withDeleted"];
    Ok(Query {
        resource: schema.resource.clone(),
        filter,
        sort,
        page,
        fields,
        expand,
        q,
        with_deleted: deleted == true
            || deleted
                .as_str()
                .is_some_and(|s| trim(s).eq_ignore_ascii_case("true")),
        context: params
            .get("context")
            .filter(|v| !v.is_null())
            .cloned()
            .unwrap_or_else(|| serde_json::json!({})),
        legacy: params["legacy"] == true,
    })
}
