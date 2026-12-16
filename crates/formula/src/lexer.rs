// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::{Fault, Span, Token};

const FORMULA_MAX_LENGTH: usize = 2000;

const TWO_CHARACTER_OPERATORS: &[&str] = &["!=", "<=", ">="];

fn is_digit(c: char) -> bool {
    c.is_ascii_digit()
}

fn is_word_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

fn is_word_part(c: char) -> bool {
    is_word_start(c) || is_digit(c)
}

fn is_whitespace(c: char) -> bool {
    c == ' ' || c == '\t' || c == '\n' || c == '\r'
}

fn end_of_run(chars: &[char], offset: usize, belongs: fn(char) -> bool) -> usize {
    let mut end = offset;
    while end < chars.len() && belongs(chars[end]) {
        end += 1;
    }
    end
}

fn scan_number(chars: &[char], start: usize) -> (Token, usize) {
    let mut end = end_of_run(chars, start, is_digit);
    let has_fraction =
        end < chars.len() && chars[end] == '.' && end + 1 < chars.len() && is_digit(chars[end + 1]);

    if has_fraction {
        end = end_of_run(chars, end + 1, is_digit);
    }

    let text: String = chars[start..end].iter().collect();

    if end < chars.len() && chars[end] == '%' {
        let token = Token {
            kind: "PERCENT",
            text,
            position: Span {
                start,
                end: end + 1,
            },
        };
        (token, end + 1)
    } else {
        let token = Token {
            kind: "NUMBER",
            text,
            position: Span { start, end },
        };
        (token, end)
    }
}

fn scan_word(chars: &[char], start: usize) -> (Token, usize) {
    let end = end_of_run(chars, start, is_word_part);
    let text: String = chars[start..end].iter().collect();
    let token = Token {
        kind: "WORD",
        text,
        position: Span { start, end },
    };
    (token, end)
}

fn scan_text(chars: &[char], start: usize) -> Result<(Token, usize), Fault> {
    let mut text = String::new();
    let mut offset = start + 1;

    while offset < chars.len() {
        let character = chars[offset];

        if character == '"' {
            let position = Span {
                start,
                end: offset + 1,
            };
            let token = Token {
                kind: "TEXT",
                text,
                position,
            };
            return Ok((token, offset + 1));
        }

        if character == '\\' {
            let escaped = if offset + 1 < chars.len() {
                chars[offset + 1]
            } else {
                '\0'
            };

            let resolved = match escaped {
                '"' => '"',
                '\\' => '\\',
                'n' => '\n',
                't' => '\t',
                _ => {
                    let end_pos = if offset + 1 < chars.len() {
                        offset + 2
                    } else {
                        offset + 1
                    };
                    return Err(Fault {
                        code: "INVALID_ESCAPE",
                        position: Span {
                            start: offset,
                            end: end_pos,
                        },
                    });
                }
            };

            text.push(resolved);
            offset += 2;
            continue;
        }

        text.push(character);
        offset += 1;
    }

    Err(Fault {
        code: "UNTERMINATED_TEXT",
        position: Span {
            start,
            end: chars.len(),
        },
    })
}

fn scan_symbol(chars: &[char], start: usize) -> Result<(Token, usize), Fault> {
    let pair: String = if start + 2 <= chars.len() {
        chars[start..start + 2].iter().collect()
    } else {
        String::new()
    };

    if TWO_CHARACTER_OPERATORS.contains(&pair.as_str()) {
        let position = Span {
            start,
            end: start + 2,
        };
        let token = Token {
            kind: "OPERATOR",
            text: pair,
            position,
        };
        return Ok((token, start + 2));
    }

    let character = chars[start];
    let position = Span {
        start,
        end: start + 1,
    };

    if "+-*/&=<>".contains(character) {
        let token = Token {
            kind: "OPERATOR",
            text: character.to_string(),
            position,
        };
        return Ok((token, start + 1));
    }

    let kind = match character {
        '(' => "OPEN_PAREN",
        ')' => "CLOSE_PAREN",
        ',' => "COMMA",
        '.' => "DOT",
        _ => {
            return Err(Fault {
                code: "UNEXPECTED_CHARACTER",
                position,
            });
        }
    };

    let token = Token {
        kind,
        text: character.to_string(),
        position,
    };
    Ok((token, start + 1))
}

pub fn tokenize(source: &str) -> Result<Vec<Token>, Fault> {
    let length = source.encode_utf16().count();
    if length > FORMULA_MAX_LENGTH {
        return Err(Fault {
            code: "FORMULA_TOO_LONG",
            position: Span {
                start: FORMULA_MAX_LENGTH,
                end: length,
            },
        });
    }
    let chars: Vec<char> = source.chars().collect();
    // Scan scalar values, but every externally observable offset counts UTF-16 units.
    let mut offsets = Vec::with_capacity(chars.len() + 1);
    offsets.push(0);
    for (index, c) in chars.iter().enumerate() {
        offsets.push(offsets[index] + c.len_utf16());
    }
    let mut tokens = Vec::new();
    let mut offset = 0;
    while let Some(&c) = chars.get(offset) {
        if is_whitespace(c) {
            offset = end_of_run(&chars, offset, is_whitespace);
            continue;
        }
        let scanned = match c {
            '0'..='9' => Ok(scan_number(&chars, offset)),
            '"' => scan_text(&chars, offset),
            _ if is_word_start(c) => Ok(scan_word(&chars, offset)),
            _ => scan_symbol(&chars, offset),
        };
        let (mut token, next) = scanned.map_err(|mut fault| {
            let p = fault.position;
            let start = offsets[p.start];
            // Unexpected characters and invalid escapes select one code unit of the offending input.
            let end = if fault.code == "UNTERMINATED_TEXT" {
                length
            } else {
                start + (p.end - p.start)
            };
            fault.position = Span { start, end };
            fault
        })?;
        token.position = Span {
            start: offsets[offset],
            end: offsets[next],
        };
        tokens.push(token);
        offset = next;
    }
    tokens.push(Token {
        kind: "END",
        text: String::new(),
        position: Span {
            start: length,
            end: length,
        },
    });
    Ok(tokens)
}
