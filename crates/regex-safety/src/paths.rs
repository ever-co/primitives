// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use super::*;
use std::rc::Rc;

// Branches share immutable units. Bound the total before reserving a Cartesian product.
struct PathUnit {
    sliding: bool,
    mandatory: bool,
    first: Set,
    consumes: Set,
    scan: Option<usize>,
}
type Path = Vec<Rc<PathUnit>>;

pub(super) fn assert_paths_slide_at_most_once(
    branches: &[Vec<Node>],
    limit: usize,
) -> Result<(), Reject> {
    let paths = unfold_branches(branches)?;
    if paths
        .iter()
        .any(|path| count_sliding_repetitions(path) > limit)
    {
        return Err(Reject::SlidingRepetition);
    }
    Ok(())
}

fn count_sliding_repetitions(path: &Path) -> usize {
    let mut involved = vec![false; path.len()];
    for (left, start) in path.iter().enumerate() {
        if !start.sliding {
            continue;
        }
        let mut paired = false;
        for (right, unit) in path.iter().enumerate().skip(left + 1) {
            // A required, disjoint first unit fixes the boundary.
            if unit.mandatory && !intersects(&unit.first, &start.consumes) {
                break;
            }
            let slides = unit.sliding && intersects(&start.consumes, &unit.consumes);
            let rescans = unit
                .scan
                .is_some_and(|width| paired || width > MAX_CONSTANT_SCAN_WIDTH);
            if slides || rescans {
                involved[left] = true;
                involved[right] = true;
            }
            paired |= slides;
        }
    }
    involved.into_iter().filter(|v| *v).count()
}

fn unfold_branches(branches: &[Vec<Node>]) -> Result<Vec<Path>, Reject> {
    let mut result = Vec::new();
    for branch in branches {
        let paths = unfold_sequence(branch)?;
        if result.len() + paths.len() > RULE_MAX_PATTERN_PATHS {
            return Err(Reject::TooComplex);
        }
        result.extend(paths);
    }
    Ok(result)
}

fn unfold_sequence(nodes: &[Node]) -> Result<Vec<Path>, Reject> {
    let mut paths: Vec<Path> = vec![vec![]];
    for node in nodes {
        let variants = unfold_node(node)?;
        if variants.len() == 1 {
            for path in &mut paths {
                path.extend_from_slice(&variants[0]);
            }
            continue;
        }
        if paths.len().saturating_mul(variants.len()) > RULE_MAX_PATTERN_PATHS {
            return Err(Reject::TooComplex);
        }
        let mut next: Vec<Path> = Vec::with_capacity(paths.len() * variants.len());
        for path in &paths {
            for variant in &variants {
                let mut new_path = path.clone();
                new_path.extend_from_slice(variant);
                next.push(new_path);
            }
        }
        paths = next;
    }
    Ok(paths)
}

fn unfold_node(node: &Node) -> Result<Vec<Path>, Reject> {
    let unit = match node {
        Node::Char(_) => unit_of(node, false, true, None),
        Node::Assertion => return Ok(vec![vec![]]),
        Node::Group {
            branches,
            look: true,
        } => {
            let width = lookaround_scan_of(branches);
            if width <= 1 {
                return Ok(vec![vec![]]);
            }
            unit_of(node, false, false, Some(width))
        }
        Node::Group { branches, .. } => {
            if !is_deterministic(node) {
                return unfold_branches(branches);
            }
            unit_of(node, false, true, counted_scan_of(node))
        }
        Node::Repeat { max: 0, .. } => return Ok(vec![vec![]]),
        Node::Repeat { body, min, .. } => {
            if is_loop(node) {
                unit_of(body, true, *min >= 1, None)
            } else if is_choice(node) {
                if contains_choice_repetition(body) {
                    let mut paths = unfold_node(body)?;
                    if paths.len() >= RULE_MAX_PATTERN_PATHS {
                        return Err(Reject::TooComplex);
                    }
                    paths.push(vec![]);
                    return Ok(paths);
                }
                unit_of(body, true, false, None)
            } else if *min == 1 {
                return unfold_node(body);
            } else {
                unit_of(body, false, true, counted_scan_of(node))
            }
        }
    };
    Ok(vec![vec![Rc::new(unit)]])
}

fn unit_of(node: &Node, sliding: bool, required: bool, scan: Option<usize>) -> PathUnit {
    let mandatory = required && !is_nullable(node);
    let first = first_set_of_node(node);
    let consumes = consumable_set_of_node(node);
    PathUnit {
        sliding,
        mandatory,
        first,
        consumes,
        scan,
    }
}

fn counted_scan_of(node: &Node) -> Option<usize> {
    if holds_counted_repetition(node) {
        Some(width_of(node))
    } else {
        None
    }
}

fn holds_counted_repetition(inner: &Node) -> bool {
    match inner {
        Node::Group { branches, look } => {
            !*look && branches.iter().flatten().any(holds_counted_repetition)
        }
        Node::Repeat { body, min, max } => {
            if min == max && *min >= 2 && width_of(inner) > 1 {
                return true;
            }
            holds_counted_repetition(body)
        }
        _ => false,
    }
}
