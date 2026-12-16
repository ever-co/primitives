// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use std::cmp::{max, min};

const MAX_CODE_UNIT: u32 = 0xffff;

// Ranges are inclusive UTF-16 units. A complemented set stores its exclusions.
#[derive(Clone)]
pub(super) struct Set {
    complement: bool,
    ranges: Vec<(u32, u32)>,
}

fn normalize(ranges: &[(u32, u32)]) -> Vec<(u32, u32)> {
    let mut sorted = ranges.to_vec();
    sorted.sort_by_key(|&(low, high)| (low, high));

    let mut merged: Vec<(u32, u32)> = Vec::new();
    for &(low, high) in &sorted {
        if let Some(last) = merged.last_mut() {
            if low <= last.1.saturating_add(1) {
                last.1 = max(last.1, high);
            } else {
                merged.push((low, high));
            }
        } else {
            merged.push((low, high));
        }
    }
    merged
}

fn intersect_ranges(left: &[(u32, u32)], right: &[(u32, u32)]) -> Vec<(u32, u32)> {
    let mut result = Vec::new();
    for &(left_low, left_high) in left {
        for &(right_low, right_high) in right {
            let low = max(left_low, right_low);
            let high = min(left_high, right_high);
            if low <= high {
                result.push((low, high));
            }
        }
    }
    normalize(&result)
}

fn subtract_ranges(from: &[(u32, u32)], remove: &[(u32, u32)]) -> Vec<(u32, u32)> {
    let mut result = from.to_vec();

    for &(remove_low, remove_high) in remove {
        let mut next = Vec::new();
        for &(low, high) in &result {
            if remove_high < low || remove_low > high {
                next.push((low, high));
                continue;
            }

            if low < remove_low {
                next.push((low, remove_low - 1));
            }
            if high > remove_high {
                next.push((remove_high + 1, high));
            }
        }
        result = next;
    }

    result
}

pub(super) fn empty_set() -> Set {
    Set {
        complement: false,
        ranges: Vec::new(),
    }
}

pub(super) fn any_set() -> Set {
    Set {
        complement: true,
        ranges: Vec::new(),
    }
}

pub(super) fn singleton(code: u32) -> Set {
    Set {
        complement: false,
        ranges: vec![(code, code)],
    }
}

pub(super) fn from_ranges(ranges: &[(u32, u32)]) -> Set {
    Set {
        complement: false,
        ranges: normalize(ranges),
    }
}

pub(super) fn single_code_unit(set: &Set) -> Option<u32> {
    if !set.complement && set.ranges.len() == 1 {
        let (low, high) = set.ranges[0];
        if low == high {
            return Some(low);
        }
    }
    None
}

pub(super) fn complement_of(set: Set) -> Set {
    Set {
        complement: !set.complement,
        ranges: set.ranges,
    }
}

pub(super) fn union(left: Set, right: Set) -> Set {
    if !left.complement && !right.complement {
        let mut combined = left.ranges;
        combined.extend(right.ranges);
        return from_ranges(&combined);
    }

    if left.complement && right.complement {
        let inter = intersect_ranges(&left.ranges, &right.ranges);
        return Set {
            complement: true,
            ranges: inter,
        };
    }

    let (negative, positive) = if left.complement {
        (left, right)
    } else {
        (right, left)
    };

    let excluded = subtract_ranges(&negative.ranges, &positive.ranges);

    Set {
        complement: true,
        ranges: excluded,
    }
}

pub(super) fn intersects(left: &Set, right: &Set) -> bool {
    if !left.complement && !right.complement {
        return !intersect_ranges(&left.ranges, &right.ranges).is_empty();
    }

    if left.complement && right.complement {
        let mut combined = left.ranges.clone();
        combined.extend(right.ranges.iter().cloned());
        let excluded = normalize(&combined);

        if excluded.len() == 1 {
            let (low, high) = excluded[0];
            if low == 0 && high >= MAX_CODE_UNIT {
                return false;
            }
        }
        return true;
    }

    let (negative, positive) = if left.complement {
        (left, right)
    } else {
        (right, left)
    };

    let remaining = subtract_ranges(&positive.ranges, &negative.ranges);
    !remaining.is_empty()
}

pub(super) fn fold_case(set: Set) -> Set {
    if set.complement {
        return set;
    }

    let mut added: Vec<(u32, u32)> = Vec::new();

    for &(low, high) in &set.ranges {
        let upper = intersect_ranges(&[(low, high)], &[(0x41, 0x5A)]);
        for (from, to) in upper {
            added.push((from + 0x20, to + 0x20));
        }

        let lower = intersect_ranges(&[(low, high)], &[(0x61, 0x7A)]);
        for (from, to) in lower {
            added.push((from - 0x20, to - 0x20));
        }

        // Conservatively treat every non-ASCII unit as a possible case overlap.
        if high > 0x7F {
            added.push((0x80, MAX_CODE_UNIT));
        }
    }

    let mut combined = set.ranges;
    combined.extend(added);
    from_ranges(&combined)
}

const WHITESPACE: &[(u32, u32)] = &[
    (0x09, 0x0D),
    (0x20, 0x20),
    (0xA0, 0xA0),
    (0x1680, 0x1680),
    (0x2000, 0x200A),
    (0x2028, 0x2029),
    (0x202F, 0x202F),
    (0x205F, 0x205F),
    (0x3000, 0x3000),
    (0xFEFF, 0xFEFF),
];

const WORD: &[(u32, u32)] = &[(0x30, 0x39), (0x41, 0x5A), (0x5F, 0x5F), (0x61, 0x7A)];

const DIGIT: &[(u32, u32)] = &[(0x30, 0x39)];

pub(super) fn escape_set(escaped: u32, in_class: bool) -> Set {
    let Some(ch) = char::from_u32(escaped) else {
        return singleton(escaped);
    };
    match ch {
        'd' => from_ranges(DIGIT),
        'D' => complement_of(from_ranges(DIGIT)),
        'w' => from_ranges(WORD),
        'W' => complement_of(from_ranges(WORD)),
        's' => from_ranges(WHITESPACE),
        'S' => complement_of(from_ranges(WHITESPACE)),
        'b' => {
            if in_class {
                singleton(0x08)
            } else {
                any_set()
            }
        }
        'f' => singleton(0x0C),
        'n' => singleton(0x0A),
        'r' => singleton(0x0D),
        't' => singleton(0x09),
        'v' => singleton(0x0B),
        _ => singleton(escaped),
    }
}
