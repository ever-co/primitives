// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use super::*;

pub(super) fn parse_pattern(pattern: &str, case_insensitive: bool) -> Result<Node, Reject> {
    let mut parser = Parser::new(pattern, case_insensitive);
    let alternatives = parser.read_alternation(0)?;

    if parser.index < parser.units.len() {
        return Err(Reject::Syntax);
    }

    parser.check_caps()?;

    Ok(Node::Group {
        branches: alternatives,
        look: false,
    })
}

struct Parser {
    units: Vec<u32>,
    index: usize,
    case_insensitive: bool,
    nodes: usize,
    loops: usize,
    groups: usize,
    alternatives: usize,
    depth: usize,
}

impl Parser {
    fn new(pattern: &str, case_insensitive: bool) -> Self {
        let units = pattern.encode_utf16().map(u32::from).collect();
        Parser {
            units,
            index: 0,
            case_insensitive,
            nodes: 0,
            loops: 0,
            groups: 0,
            alternatives: 0,
            depth: 0,
        }
    }

    fn peek(&self) -> Option<u32> {
        self.units.get(self.index).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<u32> {
        self.units.get(self.index + offset).copied()
    }

    fn starts_with(&self, prefix: &[u8]) -> bool {
        self.units[self.index..]
            .iter()
            .copied()
            .take(prefix.len())
            .eq(prefix.iter().copied().map(u32::from))
    }

    fn folded(&self, set: Set) -> Set {
        if self.case_insensitive {
            fold_case(set)
        } else {
            set
        }
    }

    fn check_caps(&self) -> Result<(), Reject> {
        if self.nodes > RULE_MAX_PATTERN_NODES {
            return Err(Reject::TooComplex);
        }
        if self.loops > RULE_MAX_PATTERN_LOOPS {
            return Err(Reject::TooComplex);
        }
        if self.groups > RULE_MAX_PATTERN_GROUPS {
            return Err(Reject::TooComplex);
        }
        if self.alternatives > RULE_MAX_PATTERN_ALTERNATIVES {
            return Err(Reject::TooComplex);
        }
        if self.depth > RULE_MAX_PATTERN_DEPTH {
            return Err(Reject::TooComplex);
        }
        Ok(())
    }

    fn read_alternation(&mut self, depth: usize) -> Result<Vec<Vec<Node>>, Reject> {
        self.depth = self.depth.max(depth);
        if self.depth > RULE_MAX_PATTERN_DEPTH {
            return Err(Reject::TooComplex);
        }

        let mut alternatives = vec![self.read_sequence(depth)?];

        while self.peek() == Some(b'|' as u32) {
            self.index += 1;
            self.alternatives += 1;
            alternatives.push(self.read_sequence(depth)?);
        }

        if alternatives.len() > 1 {
            self.alternatives += 1;
        }

        Ok(alternatives)
    }

    fn read_sequence(&mut self, depth: usize) -> Result<Vec<Node>, Reject> {
        let mut nodes = Vec::new();
        while self.index < self.units.len() {
            let c = self.peek();
            if c == Some(b'|' as u32) || c == Some(b')' as u32) {
                break;
            }
            let atom = self.read_atom(depth)?;
            let quantified = self.read_quantifier(atom)?;
            nodes.push(quantified);
        }
        Ok(nodes)
    }

    fn read_atom(&mut self, depth: usize) -> Result<Node, Reject> {
        self.nodes += 1;
        if self.nodes > RULE_MAX_PATTERN_NODES {
            return Err(Reject::TooComplex);
        }

        let character = self.peek().ok_or(Reject::Syntax)?;

        if character == b'(' as u32 {
            self.index += 1;
            self.groups += 1;

            let mut lookaround = false;
            let mut lookbehind = false;

            if self.starts_with(b"?:") {
                self.index += 2;
            } else if self.starts_with(b"?=") || self.starts_with(b"?!") {
                self.index += 2;
                lookaround = true;
            } else if self.starts_with(b"?<=") || self.starts_with(b"?<!") {
                self.index += 3;
                lookaround = true;
                lookbehind = true;
            } else if self.starts_with(b"?<") {
                self.index += self.units[self.index..]
                    .iter()
                    .position(|&unit| unit == b'>' as u32)
                    .ok_or(Reject::Syntax)?
                    + 1;
            } else if self.peek() == Some(b'?' as u32) {
                return Err(Reject::Modifier);
            }

            let mut alternatives = self.read_alternation(depth + 1)?;

            if self.peek() != Some(b')' as u32) {
                return Err(Reject::Syntax);
            }
            self.index += 1;

            if lookbehind {
                for branch in &mut alternatives {
                    reverse_sequence(branch);
                }
            }

            Ok(Node::Group {
                branches: alternatives,
                look: lookaround,
            })
        } else if character == b'[' as u32 {
            let set = self.read_character_class()?;
            Ok(Node::Char(set))
        } else if character == b'^' as u32 || character == b'$' as u32 {
            self.index += 1;
            Ok(Node::Assertion)
        } else if character == b'.' as u32 {
            self.index += 1;
            let dot_set =
                complement_of(from_ranges(&[(0x0a, 0x0a), (0x0d, 0x0d), (0x2028, 0x2029)]));
            Ok(Node::Char(dot_set))
        } else if character == b'\\' as u32 {
            let set_opt = self.read_escape(false)?;
            match set_opt {
                Some(set) => Ok(Node::Char(self.folded(set))),
                None => Ok(Node::Assertion),
            }
        } else {
            self.index += 1;
            Ok(Node::Char(self.folded(singleton(character))))
        }
    }

    fn read_escape(&mut self, in_class: bool) -> Result<Option<Set>, Reject> {
        self.index += 1;
        let escaped = self.peek().ok_or(Reject::Syntax)?;
        if !in_class {
            if (0x31..=0x39).contains(&escaped) || escaped == b'k' as u32 {
                return Err(Reject::Backreference);
            }
            if escaped == b'b' as u32 || escaped == b'B' as u32 {
                self.index += 1;
                return Ok(None);
            }
        }
        if escaped == b'c' as u32 {
            if let Some(control) = self.peek_at(1).and_then(|v| u8::try_from(v).ok())
                && (control.is_ascii_alphabetic()
                    || (in_class && (control.is_ascii_digit() || control == b'_')))
            {
                self.index += 2;
                return Ok(Some(singleton(u32::from(control % 32))));
            }
            // An incomplete control escape leaves the 'c' as a separate atom.
            return Ok(Some(singleton(0x5c)));
        }
        if (0x30..=0x37).contains(&escaped) && (in_class || escaped == 0x30) {
            let width = if escaped <= 0x33 { 3 } else { 2 };
            let mut value = 0;
            for _ in 0..width {
                let Some(unit @ 0x30..=0x37) = self.peek() else {
                    break;
                };
                value = value * 8 + (unit - 0x30);
                self.index += 1;
            }
            return Ok(Some(singleton(value)));
        }
        self.index += 1;
        if escaped == b'x' as u32 || escaped == b'u' as u32 {
            let width = if escaped == b'x' as u32 { 2 } else { 4 };
            // Only a complete escape consumes the following digits.
            if let Some(digits) = self.units.get(self.index..self.index + width)
                && let Some(value) = digits.iter().try_fold(0, |v, &unit| {
                    char::from_u32(unit)?.to_digit(16).map(|d| v * 16 + d)
                })
            {
                self.index += width;
                return Ok(Some(singleton(value)));
            }
            return Ok(Some(singleton(escaped)));
        }
        Ok(Some(escape_set(escaped, in_class)))
    }

    fn read_character_class(&mut self) -> Result<Set, Reject> {
        self.index += 1;
        let negated = self.peek() == Some(b'^' as u32);
        if negated {
            self.index += 1;
        }

        let mut members = empty_set();

        while self.index < self.units.len() {
            if self.peek() == Some(b']' as u32) {
                break;
            }

            let low = self.read_class_member()?;

            if self.peek() == Some(b'-' as u32)
                && self.index + 1 < self.units.len()
                && self.peek_at(1) != Some(b']' as u32)
            {
                self.index += 1;
                let high = self.read_class_member()?;

                let from = single_code_unit(&low);
                let to = single_code_unit(&high);

                if let (Some(f), Some(t)) = (from, to) {
                    let min = f.min(t);
                    let max = f.max(t);
                    members = union(members, from_ranges(&[(min, max)]));
                } else {
                    members = union(members, low);
                    members = union(members, singleton(0x2d));
                    members = union(members, high);
                }
                continue;
            }

            members = union(members, low);
        }

        if self.peek() != Some(b']' as u32) {
            return Err(Reject::Syntax);
        }
        self.index += 1;

        if negated {
            Ok(complement_of(members))
        } else {
            Ok(self.folded(members))
        }
    }

    fn read_class_member(&mut self) -> Result<Set, Reject> {
        if self.peek() == Some(b'\\' as u32) {
            let member = self.read_escape(true)?;
            match member {
                Some(set) => Ok(set),
                None => Err(Reject::Syntax),
            }
        } else {
            let code = self.peek().ok_or(Reject::Syntax)?;
            self.index += 1;
            Ok(singleton(code))
        }
    }

    fn read_quantifier(&mut self, atom: Node) -> Result<Node, Reject> {
        let character = self.peek();
        let min: usize;
        let max: usize;

        if character == Some(b'*' as u32) {
            self.index += 1;
            min = 0;
            max = usize::MAX;
        } else if character == Some(b'+' as u32) {
            self.index += 1;
            min = 1;
            max = usize::MAX;
        } else if character == Some(b'?' as u32) {
            self.index += 1;
            min = 0;
            max = 1;
        } else if character == Some(b'{' as u32) {
            match self.read_brace_quantifier() {
                Some((m, mx)) => {
                    min = m;
                    max = mx;
                }
                None => return Ok(atom),
            }
        } else {
            return Ok(atom);
        }

        if self.peek() == Some(b'?' as u32) {
            self.index += 1;
        }

        if min > RULE_MAX_PATTERN_REPETITION
            || (max != usize::MAX && max > RULE_MAX_PATTERN_REPETITION)
        {
            return Err(Reject::TooComplex);
        }

        let node = Node::Repeat {
            body: Box::new(atom),
            min,
            max,
        };

        if is_choice(&node) {
            self.loops += 1;
        }

        self.nodes += 1;

        Ok(node)
    }

    // Do not advance on an incomplete quantifier, which is literal text in this grammar.
    fn read_brace_quantifier(&mut self) -> Option<(usize, usize)> {
        let mut cursor = self.index + 1;
        let min = self.decimal(&mut cursor)?;
        let max = if self.units.get(cursor) == Some(&0x2c) {
            cursor += 1;
            self.decimal(&mut cursor).unwrap_or(usize::MAX)
        } else {
            min
        };
        if self.units.get(cursor) != Some(&0x7d) {
            return None;
        }
        self.index = cursor + 1;
        Some((min, max))
    }

    fn decimal(&self, cursor: &mut usize) -> Option<usize> {
        let start = *cursor;
        let mut n = 0;
        while let Some(digit @ 0x30..=0x39) = self.units.get(*cursor).copied() {
            // Reserve usize::MAX for omitted upper bounds, even for long digit strings.
            n = (n * 10 + (digit - 0x30) as usize).min(RULE_MAX_PATTERN_REPETITION + 1);
            *cursor += 1;
        }
        (*cursor > start).then_some(n)
    }
}
