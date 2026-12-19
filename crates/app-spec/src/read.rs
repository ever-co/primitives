// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::document::AppDocument;
use crate::form::check_form;
use crate::issues::AppIssueLevel;
use serde::{Deserialize, Deserializer};
use serde_json::Value;

/// A value that can be anything is also there when it is null.
pub(crate) fn there<'de, D: Deserializer<'de>>(source: D) -> Result<Option<Value>, D::Error> {
    Value::deserialize(source).map(Some)
}

/// The document with its types. The notes of its author and keys for other readers are left out, so that
/// nothing can act on them. `None` if a value has a wrong form or the version is newer than this crate:
/// `check_document` says what it is. Other mistakes do not matter here, so check the document first. The
/// document of `resolve_document` can be read in the same way.
#[must_use]
pub fn read_document(document: &Value) -> Option<AppDocument> {
    let (findings, value) = check_form(document);
    let mut issues = findings.iter().map(|finding| &finding.issue);
    if issues.any(|issue| issue.level == AppIssueLevel::Error) {
        return None;
    }
    serde_json::from_value(value).ok()
}
