// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use super::*;

pub(super) fn is_choice(node: &Node) -> bool {
    match node {
        Node::Repeat { body, min, max } => *min != *max || (*max > 1 && has_choice(body)),
        _ => false,
    }
}

pub(super) fn is_loop(node: &Node) -> bool {
    match node {
        Node::Repeat { max, .. } => *max >= 2 && is_choice(node),
        _ => false,
    }
}

pub(super) fn reverse_sequence(nodes: &mut [Node]) {
    nodes.reverse();
    for node in nodes.iter_mut() {
        reverse_node(node);
    }
}

fn reverse_node(node: &mut Node) {
    match node {
        Node::Group {
            branches,
            look: false,
        } => {
            for branch in branches {
                reverse_sequence(branch);
            }
        }
        Node::Repeat { body, .. } => {
            reverse_node(body);
        }
        _ => {}
    }
}

pub(super) fn has_choice(node: &Node) -> bool {
    match node {
        Node::Char(_) | Node::Assertion => false,
        Node::Group { branches, .. } => {
            branches.len() > 1
                || branches.iter().flatten().any(has_choice)
                || is_scanning_lookaround(node)
        }
        Node::Repeat { body, min, max } => *min != *max || has_choice(body),
    }
}

pub(super) fn contains_choice_repetition(node: &Node) -> bool {
    match node {
        Node::Group { branches, .. } => {
            is_scanning_lookaround(node)
                || branches.iter().flatten().any(contains_choice_repetition)
        }
        Node::Repeat { body, .. } => is_choice(node) || contains_choice_repetition(body),
        _ => false,
    }
}

pub(super) fn lookaround_scan_of(branches: &[Vec<Node>]) -> usize {
    if deterministic_group(branches) {
        group_width(branches)
    } else {
        usize::MAX
    }
}

pub(super) fn is_scanning_lookaround(node: &Node) -> bool {
    matches!(node, Node::Group { branches, look:true } if lookaround_scan_of(branches) > 1)
}

fn group_width(branches: &[Vec<Node>]) -> usize {
    branches
        .iter()
        .map(|branch| branch.iter().map(width_of).fold(0, usize::saturating_add))
        .max()
        .unwrap_or(0)
}

pub(super) fn width_of(node: &Node) -> usize {
    match node {
        Node::Char(_) => 1,
        Node::Assertion | Node::Group { look: true, .. } => 0,
        Node::Group { branches, .. } => group_width(branches),
        Node::Repeat { body, max, .. } => width_of(body).saturating_mul(*max),
    }
}

fn deterministic_group(branches: &[Vec<Node>]) -> bool {
    branches.iter().flatten().all(is_deterministic)
        && (branches.len() == 1 || branches_are_disjoint(branches))
}

pub(super) fn is_deterministic(node: &Node) -> bool {
    match node {
        Node::Char(_) | Node::Assertion => true,
        Node::Group { look: true, .. } => !is_scanning_lookaround(node),
        Node::Group { branches, .. } => deterministic_group(branches),
        Node::Repeat { body, min, max } => *min == *max && is_deterministic(body),
    }
}

pub(super) fn branches_are_disjoint(alternatives: &[Vec<Node>]) -> bool {
    if alternatives
        .iter()
        .any(|branch| branch.iter().all(is_nullable))
    {
        return false;
    }
    let firsts: Vec<Set> = alternatives
        .iter()
        .map(|b| first_set_of_sequence(b))
        .collect();
    for i in 0..firsts.len() {
        for j in (i + 1)..firsts.len() {
            if intersects(&firsts[i], &firsts[j]) {
                return false;
            }
        }
    }
    true
}

pub(super) fn is_nullable(node: &Node) -> bool {
    match node {
        Node::Char(_) => false,
        Node::Assertion => true,
        Node::Group { branches, look } => {
            if *look {
                return true;
            }
            branches.iter().any(|branch| branch.iter().all(is_nullable))
        }
        Node::Repeat { body, min, .. } => *min == 0 || is_nullable(body),
    }
}

pub(super) fn first_set_of_sequence(nodes: &[Node]) -> Set {
    let mut result = empty_set();
    for node in nodes.iter() {
        result = union(result, first_set_of_node(node));
        if !is_nullable(node) {
            break;
        }
    }
    result
}

pub(super) fn first_set_of_node(node: &Node) -> Set {
    match node {
        Node::Char(set) => set.clone(),
        Node::Assertion => empty_set(),
        Node::Group { branches, look } => {
            if *look {
                return empty_set();
            }
            let mut result = empty_set();
            for branch in branches.iter() {
                result = union(result, first_set_of_sequence(branch));
            }
            result
        }
        Node::Repeat { body, max, .. } => {
            if *max == 0 {
                return empty_set();
            }
            first_set_of_node(body)
        }
    }
}

pub(super) fn consumable_set_of_node(node: &Node) -> Set {
    match node {
        Node::Char(set) => set.clone(),
        Node::Assertion => empty_set(),
        Node::Group { branches, look } => {
            if *look {
                return empty_set();
            }
            let mut result = empty_set();
            for branch in branches.iter() {
                for child in branch.iter() {
                    result = union(result, consumable_set_of_node(child));
                }
            }
            result
        }
        Node::Repeat { body, max, .. } => {
            if *max == 0 {
                return empty_set();
            }
            consumable_set_of_node(body)
        }
    }
}
