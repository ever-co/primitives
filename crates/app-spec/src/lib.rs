// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

mod block;
mod check;
mod form;
mod issues;
mod rules;
mod schedule;

pub use check::check_document;
pub use form::{APP_DOCUMENT_SCHEMA, app_spec_version_of, environments_of, is_secret_setting};
pub use issues::{
    AppFix, AppIssue, AppIssueCode, AppIssueLevel, AppParam, AppRule, app_rules, compare_issues,
    newest_app_spec_version,
};
pub use rules::AppFacts;
