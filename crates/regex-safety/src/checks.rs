// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use super::*;

pub(super) fn assert_loops_deterministic(node: &Node, inside_loop: bool) -> Result<(), Reject> {
    match node {
        Node::Char(_) | Node::Assertion => Ok(()),
        Node::Group { branches, .. } => {
            if inside_loop && branches.len() > 1 && !branches_are_disjoint(branches) {
                return Err(Reject::AmbiguousAlternation);
            }
            for branch in branches {
                for child in branch {
                    assert_loops_deterministic(child, inside_loop)?;
                }
            }
            if inside_loop && is_scanning_lookaround(node) {
                return Err(Reject::ScanningLookaround);
            }
            Ok(())
        }
        Node::Repeat { body, .. } => {
            let choice = is_choice(node);
            let repeating = is_loop(node);
            if choice && inside_loop {
                return Err(Reject::StarHeight);
            }
            if repeating && is_nullable(body) {
                return Err(Reject::NullableRepetition);
            }
            assert_loops_deterministic(body, inside_loop || repeating)?;
            Ok(())
        }
    }
}

pub(super) fn assert_ambiguity_within_budget(root: &Node) -> Result<(), Reject> {
    let product = ambiguity_of(root, false);
    if product > RULE_MAX_PATTERN_AMBIGUITY {
        return Err(Reject::AmbiguousAlternation);
    }
    Ok(())
}

fn ambiguity_of(node: &Node, inside_loop: bool) -> usize {
    match node {
        Node::Group { branches, .. } => {
            let mut product = 1usize;
            for branch in branches {
                for child in branch {
                    let child_ambiguity = ambiguity_of(child, inside_loop);
                    product = product.saturating_mul(child_ambiguity);
                    product = product.min(RULE_MAX_PATTERN_AMBIGUITY + 1);
                }
            }
            if !inside_loop && branches.len() > 1 && !branches_are_disjoint(branches) {
                product = product.saturating_mul(branches.len());
            }
            product.min(RULE_MAX_PATTERN_AMBIGUITY + 1)
        }
        Node::Repeat { body, min, max } => {
            let mut product = ambiguity_of(body, inside_loop || is_loop(node));
            if !inside_loop
                && *min == 0
                && *max == 1
                && (contains_choice_repetition(body) || is_nullable(body))
            {
                product = product.saturating_mul(2);
            }
            product.min(RULE_MAX_PATTERN_AMBIGUITY + 1)
        }
        _ => 1,
    }
}

pub(super) fn assert_lookarounds_linear(node: &Node) -> Result<(), Reject> {
    match node {
        Node::Group { branches, look } => {
            if *look {
                assert_paths_slide_at_most_once(branches, 1)?;
            }
            for branch in branches {
                for child in branch {
                    assert_lookarounds_linear(child)?;
                }
            }
            Ok(())
        }
        Node::Repeat { body, .. } => assert_lookarounds_linear(body),
        _ => Ok(()),
    }
}
