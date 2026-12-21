// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use serde::Serialize;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BulkOperation {
    Create,
    Update,
    Delete,
    Upsert,
}

impl BulkOperation {
    pub(crate) fn parse(text: &str) -> Option<Self> {
        match text {
            "create" => Some(Self::Create),
            "update" => Some(Self::Update),
            "delete" => Some(Self::Delete),
            "upsert" => Some(Self::Upsert),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Upsert,
    Replace,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Strategy {
    Refuse,
    Preview,
    Atomic,
    Individual,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct PendingItem {
    pub index: usize,
    pub operation: BulkOperation,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Reason {
    InvalidItem,
    InvalidOperation,
    MissingField,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct BulkIssue {
    pub index: usize,
    pub reason: Reason,
    pub field: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkPlan {
    pub mode: Mode,
    pub atomic: bool,
    pub dry_run: bool,
    pub total: usize,
    pub strategy: Strategy,
    pub pending: Vec<PendingItem>,
    pub issues: Vec<BulkIssue>,
}
