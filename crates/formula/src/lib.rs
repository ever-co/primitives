// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use serde::Serialize;

mod check;
mod signature;
pub use check::{Checked, Diagnostic, Type, compile, compile_with};
mod calendar;
mod eval;
mod number;
mod ops;
mod value;
pub use value::{Budget, Val};
mod conditions;
pub use conditions::evaluate_conditions;
pub use ever_rules::{PatternHost, Trace};
mod extension;
pub use ever_money::Decimal;
pub use extension::{Catalogue, Function, Step};
mod lexer;
mod parser;
pub use lexer::tokenize;
pub use parser::{Formula, parse};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Fault {
    pub code: &'static str,
    pub position: Span,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Token {
    pub kind: &'static str,
    pub text: String,
    pub position: Span,
}
