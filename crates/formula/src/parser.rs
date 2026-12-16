// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::{Fault, Span, Token, tokenize};
use serde_json::{Value, json};

#[derive(Debug)]
pub(crate) enum Expr {
    Number(String, bool),
    Text(String),
    Boolean(bool),
    Null,
    Path(Vec<String>),
    Call(String, Vec<usize>),
    Unary(String, usize),
    Binary(String, usize, usize),
}

#[derive(Debug)]
pub(crate) struct Node {
    pub kind: Expr,
    pub position: Span,
    group: Option<Span>,
}
impl Node {
    fn extent(&self) -> Span {
        self.group.unwrap_or(self.position)
    }
}

/// Children always precede their parent. Long chains need no recursive allocation or traversal.
#[derive(Debug)]
pub struct Formula {
    pub(crate) nodes: Vec<Node>,
    pub(crate) root: usize,
}
impl Formula {
    /// Export the portable tree with original source spans.
    #[must_use]
    pub fn to_json(&self) -> Value {
        let mut built: Vec<Value> = Vec::with_capacity(self.nodes.len());
        for node in &self.nodes {
            let mut item = match &node.kind {
                Expr::Null => json!({"kind":"null"}),
                Expr::Number(digits, percent) => {
                    json!({"kind":"number","digits":digits,"percent":percent})
                }
                Expr::Text(v) => json!({"kind":"text","value":v}),
                Expr::Boolean(v) => json!({"kind":"boolean","value":v}),
                Expr::Path(v) => json!({"kind":"path","segments":v}),
                Expr::Call(name, args) => {
                    let mut call = json!({"kind":"call","name":name});
                    call["args"] = Value::Array(args.iter().map(|&id| built[id].take()).collect());
                    call
                }
                Expr::Unary(op, id) => {
                    let mut unary = json!({"kind":"unary","operator":op});
                    unary["operand"] = built[*id].take();
                    unary
                }
                Expr::Binary(op, left, right) => {
                    let mut binary = json!({"kind":"binary","operator":op});
                    binary["left"] = built[*left].take();
                    binary["right"] = built[*right].take();
                    binary
                }
            };
            item["position"] = json!(node.position);
            if let Some(span) = node.group {
                item["group"] = json!(span);
            }
            built.push(item);
        }
        built[self.root].take()
    }
}

struct Parser {
    tokens: Vec<Token>,
    index: usize,
    nodes: Vec<Node>,
}

fn precedence(token: &Token) -> Option<u8> {
    match (token.kind, token.text.as_str()) {
        ("WORD", op) if op.eq_ignore_ascii_case("or") => Some(1),
        ("WORD", op) if op.eq_ignore_ascii_case("and") => Some(2),
        ("OPERATOR", "=" | "!=" | "<" | "<=" | ">" | ">=") => Some(4),
        ("OPERATOR", "&") => Some(5),
        ("OPERATOR", "+" | "-") => Some(6),
        ("OPERATOR", "*" | "/") => Some(7),
        _ => None,
    }
}

impl Parser {
    fn peek(&self) -> &Token {
        &self.tokens[self.index]
    }
    fn advance(&mut self) -> Token {
        let token = self.peek().clone();
        if token.kind != "END" {
            self.index += 1;
        }
        token
    }
    fn expected(&mut self, kind: &str) -> Result<Token, Fault> {
        if self.peek().kind != kind {
            return Err(self.peek().fault("UNEXPECTED_TOKEN"));
        }
        Ok(self.advance())
    }
    fn push(&mut self, kind: Expr, position: Span) -> usize {
        let id = self.nodes.len();
        self.nodes.push(Node {
            kind,
            position,
            group: None,
        });
        id
    }
    fn extent(&self, id: usize) -> Span {
        self.nodes[id].extent()
    }

    fn expression(&mut self, min: u8, depth: usize) -> Result<usize, Fault> {
        let mut left = self.prefix(min, depth)?;
        let mut compared = false;
        while let Some(level) = precedence(self.peek()) {
            if level < min {
                break;
            }
            if compared && level == 4 {
                return Err(self.peek().fault("CHAINED_COMPARISON"));
            }
            compared = level == 4;
            let op = self.advance().text.to_ascii_lowercase();
            let right = self.expression(level + 1, depth)?;
            let pos = Span {
                start: self.extent(left).start,
                end: self.extent(right).end,
            };
            left = self.push(Expr::Binary(op, left, right), pos);
        }
        Ok(left)
    }

    fn prefix(&mut self, min: u8, depth: usize) -> Result<usize, Fault> {
        let token = self.advance();
        let position = token.position;
        let lowered = token.text.to_ascii_lowercase();
        let unary = match (token.kind, lowered.as_str()) {
            ("WORD", "not") if min <= 3 => Some(3),
            ("OPERATOR", "-") => Some(8),
            _ => None,
        };
        if let Some(level) = unary {
            token.check_depth(depth)?;
            let id = self.expression(level, depth + 1)?;
            let pos = Span {
                start: position.start,
                end: self.extent(id).end,
            };
            return Ok(self.push(Expr::Unary(lowered, id), pos));
        }
        let kind = match (token.kind, lowered.as_str()) {
            ("NUMBER" | "PERCENT", _) => {
                let (integer, fraction) = token.text.split_once('.').unwrap_or((&token.text, ""));
                if integer.trim_start_matches('0').len() > 30
                    || fraction.trim_end_matches('0').len() > 18
                {
                    return Err(token.fault("NUMBER_OUT_OF_RANGE"));
                }
                Expr::Number(token.text, token.kind == "PERCENT")
            }
            ("TEXT", _) => Expr::Text(token.text),
            ("WORD", "null") => Expr::Null,
            ("WORD", "true" | "false") => Expr::Boolean(lowered == "true"),
            ("WORD", "not" | "and" | "or") => return Err(token.fault("UNEXPECTED_TOKEN")),
            ("WORD", _) if self.peek().kind == "OPEN_PAREN" => {
                token.check_depth(depth)?;
                self.advance();
                let mut args = Vec::new();
                if self.peek().kind != "CLOSE_PAREN" {
                    loop {
                        args.push(self.expression(1, depth + 1)?);
                        if self.peek().kind != "COMMA" {
                            break;
                        }
                        self.advance();
                    }
                }
                let close = self.expected("CLOSE_PAREN")?;
                let pos = Span {
                    start: position.start,
                    end: close.position.end,
                };
                return Ok(self.push(Expr::Call(lowered, args), pos));
            }
            ("WORD", _) => {
                let mut segments = vec![token.text];
                let mut pos = position;
                while self.peek().kind == "DOT" {
                    self.advance();
                    let segment = self.expected("WORD")?;
                    pos.end = segment.position.end;
                    segments.push(segment.text);
                }
                if self.peek().kind == "OPEN_PAREN" {
                    return Err(self.peek().fault("UNEXPECTED_TOKEN"));
                }
                return Ok(self.push(Expr::Path(segments), pos));
            }
            ("OPEN_PAREN", _) => {
                token.check_depth(depth)?;
                let id = self.expression(1, depth + 1)?;
                let close = self.expected("CLOSE_PAREN")?;
                self.nodes[id].group = Some(Span {
                    start: position.start,
                    end: close.position.end,
                });
                return Ok(id);
            }
            _ => return Err(token.fault("UNEXPECTED_TOKEN")),
        };
        Ok(self.push(kind, position))
    }
}
impl Token {
    fn fault(&self, code: &'static str) -> Fault {
        Fault {
            code,
            position: self.position,
        }
    }
    fn check_depth(&self, depth: usize) -> Result<(), Fault> {
        if depth >= 32 {
            return Err(self.fault("FORMULA_TOO_DEEP"));
        }
        Ok(())
    }
}

/// Parse and validate the shape of an expression before checking a host schema.
pub fn parse(source: &str) -> Result<Formula, Fault> {
    let mut parser = Parser {
        tokens: tokenize(source)?,
        index: 0,
        nodes: Vec::new(),
    };
    if parser.peek().kind == "END" {
        return Err(parser.peek().fault("EMPTY_FORMULA"));
    }
    let root = parser.expression(1, 0)?;
    parser.expected("END")?;
    Ok(Formula {
        nodes: parser.nodes,
        root,
    })
}
