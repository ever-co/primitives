// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use oxc_allocator::Allocator;
use oxc_regular_expression::{LiteralParser, Options};

// The grammar parser descends recursively. Check unescaped group delimiters
// iteratively first so depth is bounded even for malformed expressions.
fn check_nesting(pattern: &str) -> Result<(), Reject> {
    let (mut depth, mut peak) = (0usize, 0usize);
    let mut class = false;
    let mut units = pattern.bytes();
    while let Some(unit) = units.next() {
        match unit {
            b'\\' => {
                units.next().ok_or(Reject::Syntax)?;
            }
            b']' if class => class = false,
            _ if class => {}
            b'[' => class = true,
            b'(' => {
                depth += 1;
                peak = peak.max(depth);
            }
            b')' => depth = depth.checked_sub(1).ok_or(Reject::Syntax)?,
            _ => {}
        }
    }
    if class || depth != 0 {
        return Err(Reject::Syntax);
    }
    // Include the outer non-capturing group added for whole-value matches.
    if peak > RULE_MAX_PATTERN_DEPTH + 1 {
        return Err(Reject::TooComplex);
    }
    Ok(())
}

fn syntax(source: &str, case_insensitive: bool) -> bool {
    let arena = Allocator::default();
    let flags = if case_insensitive { "i" } else { "" };
    LiteralParser::new(&arena, source, Some(flags), Options::default())
        .parse()
        .is_ok()
}

mod ast;
mod checks;
mod parser;
mod paths;
mod sets;

use ast::*;
use checks::*;
use parser::parse_pattern;
use paths::assert_paths_slide_at_most_once;
use sets::*;

pub const RULE_MAX_PATTERN_LENGTH: usize = 256;

pub const RULE_MAX_MATCH_INPUT: usize = 512;
pub const RULE_MAX_PATTERN_LOOPS: usize = 16;
pub const RULE_MAX_PATTERN_GROUPS: usize = 12;
pub const RULE_MAX_PATTERN_ALTERNATIVES: usize = 24;
pub const RULE_MAX_PATTERN_NODES: usize = 400;
pub const RULE_MAX_PATTERN_DEPTH: usize = 10;
pub const RULE_MAX_PATTERN_REPETITION: usize = 1000;
pub const RULE_MAX_PATTERN_PATHS: usize = 256;
pub const RULE_MAX_PATTERN_AMBIGUITY: usize = 16;
const MAX_SLIDING_REPETITIONS: usize = 2;
const MAX_CONSTANT_SCAN_WIDTH: usize = 16;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reject {
    Empty,
    TooLong,
    Syntax,
    Backreference,
    Modifier,
    StarHeight,
    ScanningLookaround,
    AmbiguousAlternation,
    NullableRepetition,
    SlidingRepetition,
    TooComplex,
}

impl Reject {
    /// Stable reason for an invalid pattern. No pattern text is included.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Empty => "EMPTY",
            Self::TooLong => "TOO_LONG",
            Self::Syntax => "SYNTAX",
            Self::Backreference => "BACKREFERENCE",
            Self::Modifier => "MODIFIER",
            Self::StarHeight => "STAR_HEIGHT",
            Self::ScanningLookaround => "SCANNING_LOOKAROUND",
            Self::AmbiguousAlternation => "AMBIGUOUS_ALTERNATION",
            Self::NullableRepetition => "NULLABLE_REPETITION",
            Self::SlidingRepetition => "SLIDING_REPETITION",
            Self::TooComplex => "TOO_COMPLEX",
        }
    }
}

impl std::fmt::Display for Reject {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(self.code())
    }
}
impl std::error::Error for Reject {}

enum Node {
    Char(Set),
    Assertion,
    Group {
        branches: Vec<Vec<Node>>,
        look: bool,
    },
    Repeat {
        body: Box<Node>,
        min: usize,
        max: usize,
    },
}

/// Check a pattern with a caller-supplied limit up to the shared maximum.
pub fn analyze_pattern(
    pattern: &str,
    max_length: usize,
    case_insensitive: bool,
) -> Result<(), Reject> {
    if pattern.is_empty() {
        return Err(Reject::Empty);
    }
    let limit = max_length.min(RULE_MAX_PATTERN_LENGTH);
    if pattern.encode_utf16().nth(limit).is_some() {
        return Err(Reject::TooLong);
    }
    let source = anchored(pattern);
    check_nesting(&source)?;
    if !syntax(&source, case_insensitive) {
        return Err(Reject::Syntax);
    }
    let root = parse_pattern(pattern, case_insensitive)?;
    assert_loops_deterministic(&root, false)?;
    assert_ambiguity_within_budget(&root)?;
    assert_lookarounds_linear(&root)?;
    match &root {
        Node::Group { branches, .. } => {
            assert_paths_slide_at_most_once(branches, MAX_SLIDING_REPETITIONS)
        }
        _ => Err(Reject::TooComplex),
    }
}

/// Return the first rejection in the shared validation order.
pub fn describe_pattern(pattern: &str, case_insensitive: bool) -> Result<(), Reject> {
    analyze_pattern(pattern, RULE_MAX_PATTERN_LENGTH, case_insensitive)
}

#[must_use]
pub fn is_safe_pattern(pattern: &str, case_insensitive: bool) -> bool {
    describe_pattern(pattern, case_insensitive).is_ok()
}

fn anchored(pattern: &str) -> String {
    format!("^(?:{pattern})$")
}

/// Return a whole-value source only on success. A host must still bound every input.
pub fn sanitize_reg_exp(pattern: &str, case_insensitive: bool) -> Result<String, Reject> {
    describe_pattern(pattern, case_insensitive)?;
    Ok(anchored(pattern))
}

/// Count the subject using the same UTF-16 units as the JavaScript host.
#[must_use]
pub fn subject_within_limit(subject: &str) -> bool {
    subject.encode_utf16().nth(RULE_MAX_MATCH_INPUT).is_none()
}
