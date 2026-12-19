// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

mod access;
mod block;
mod check;
mod document;
mod form;
mod generated;
mod issues;
mod names;
mod read;
mod reference;
mod resolve;
mod rights;
mod rules;
mod schedule;
mod settings;

pub use access::{APP_CATEGORIES, AppRight};
pub use check::check_document;
pub use document::*;
pub use form::{APP_DOCUMENT_SCHEMA, app_spec_version_of, environments_of, is_secret_setting};
pub use issues::{
    AppFix, AppIssue, AppIssueCode, AppIssueLevel, AppParam, AppRule, app_rules, compare_issues,
    issue_of, newest_app_spec_version,
};
pub use read::read_document;
pub use resolve::{AppOrigins, AppPlace, ResolvedDocument, origin_of, resolve_document};
pub use rights::{
    Right, RightChange, RightKind, RightLine, compare_rights, hash_rights, keep_rights,
    preview_rights, rights_of,
};
pub use rules::AppFacts;
