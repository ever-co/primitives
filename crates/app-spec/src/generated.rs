// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::block::{Block, Field};

const HEX: &str = "0123456789abcdef";
const ALNUM: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";

/// Number of characters of a generated value.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Length {
    Fixed(u32),
    /// It is not always the same.
    Open,
    Unknown,
}

fn bytes_of(made: Block<'_>) -> Option<u32> {
    match made.whole("bytes") {
        Field::Absent => Some(32),
        bytes => bytes.given(),
    }
}

pub(crate) fn length_of(made: Block<'_>) -> Length {
    let fixed = match made.text("kind") {
        Field::Given("base64") => bytes_of(made).map(|bytes| 4 * bytes.div_ceil(3)),
        Field::Given("hex") => bytes_of(made).map(|bytes| 2 * bytes),
        Field::Given("chars") => match made.whole("length") {
            Field::Absent => Some(32),
            length => length.given(),
        },
        Field::Given("uuid") => Some(36),
        Field::Given("keypair") => {
            let format = made.block("keypair").then(|pair| pair.text("format"));
            match format {
                Field::Wrong => None,
                Field::Given("base64url-raw") => Some(43),
                Field::Given(_) | Field::Absent => return Length::Open,
            }
        }
        _ => None,
    };
    fixed.map_or(Length::Unknown, Length::Fixed)
}

/// Three values as they could be generated. They are always the same, and between them they start with a
/// small letter, a capital letter and a digit as far as the kind has them. Empty when the number of
/// characters is not fixed.
pub(crate) fn samples_of(made: Block<'_>) -> Vec<String> {
    let kind = made.text("kind").given().unwrap_or_default();
    let Length::Fixed(length) = length_of(made) else {
        return Vec::new();
    };
    let more = match (kind, made.text("alphabet")) {
        ("base64", _) => "+/",
        ("chars", Field::Absent | Field::Given("alnum")) => "",
        ("chars", Field::Given("alnum-symbols")) => "!#%+,-.:=?@^_~",
        ("chars", Field::Given("base64url")) | ("keypair", _) => "-_",
        ("chars", Field::Given(_)) | ("hex" | "uuid", _) => HEX,
        _ => return Vec::new(),
    };
    let letters = if more == HEX {
        HEX.to_owned()
    } else {
        format!("{ALNUM}{more}")
    };
    let letters: Vec<char> = letters.chars().collect();
    let starts = if more == HEX { [0, 10, 5] } else { [0, 26, 52] };
    let sample = |start: usize| -> String {
        let positions = (0..length as usize).map(|at| (start + 5 * at) % letters.len());
        match kind {
            "uuid" => positions
                .enumerate()
                .map(|(at, position)| match at {
                    8 | 13 | 18 | 23 => '-',
                    14 => '4',
                    19 => letters[8 + start % 4],
                    _ => letters[position],
                })
                .collect(),
            "base64" | "keypair" => {
                // The last letter has bits that are not used, they are zero. A key has 32 bytes and no `=`
                // at its end.
                let is_key = kind == "keypair";
                let bytes = if is_key { Some(32) } else { bytes_of(made) };
                let unused = (3 - bytes.unwrap_or_default() as usize % 3) % 3;
                let last = length as usize - if is_key { 0 } else { unused } - 1;
                let step = [1, 4, 16][unused];
                positions
                    .enumerate()
                    .map(|(at, position)| match at {
                        _ if at > last => '=',
                        _ if at == last => letters[position / step * step],
                        _ => letters[position],
                    })
                    .collect()
            }
            _ => positions.map(|position| letters[position]).collect(),
        }
    };
    starts.map(sample).into()
}

/// Whether a regular expression looks ahead or back, or repeats what it found before. An engine that
/// always ends in good time cannot do that.
pub(crate) fn looks_around(pattern: &str) -> bool {
    let mut rest = pattern.as_bytes();
    let mut in_class = false;
    while let [letter, after @ ..] = rest {
        rest = after;
        match letter {
            b'\\' => {
                let Some((escaped, after)) = after.split_first() else {
                    return false;
                };
                if matches!(escaped, b'1'..=b'9' | b'k') {
                    return true;
                }
                rest = after;
            }
            _ if in_class => in_class = *letter != b']',
            b'[' => {
                in_class = true;
                rest = rest.strip_prefix(b"^").unwrap_or(rest);
                rest = rest.strip_prefix(b"]").unwrap_or(rest);
            }
            b'(' => {
                let special: [&[u8]; 5] = [b"?=", b"?!", b"?<=", b"?<!", b"?>"];
                if special.iter().any(|start| after.starts_with(start)) {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}
