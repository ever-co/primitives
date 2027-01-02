// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use serde::{Deserialize, Serialize};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";
const JPEG: &[u8] = b"\xff\xd8\xff";
const GIF_HEADER: usize = 13;
const GIF_EXTENSION: u8 = 0x21;
const GIF_IMAGE: u8 = 0x2c;
const GIF_END: u8 = 0x3b;
const WEBP_ANIMATION_FLAG: u8 = 0x02;

/// Whether a picture shows one image, several in turn, or cannot be told.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Motion {
    Still,
    Animated,
    Unknown,
}

fn four(bytes: &[u8], at: usize) -> Option<[u8; 4]> {
    bytes.get(at..)?.first_chunk::<4>().copied()
}

fn length(number: u32) -> Option<usize> {
    usize::try_from(number).ok()
}

fn png_motion(bytes: &[u8]) -> Option<Motion> {
    let mut at = PNG.len();
    loop {
        let size = length(u32::from_be_bytes(four(bytes, at)?))?;
        let kind = four(bytes, at + 4)?;
        four(bytes, at + 8)?;
        match &kind {
            b"acTL" => return Some(Motion::Animated),
            b"IEND" => return Some(Motion::Still),
            _ => at = at.checked_add(12)?.checked_add(size)?,
        }
    }
}

/// The bytes of a GIF colour table, or 0 when `flags` announce none.
fn colour_table(flags: u8) -> usize {
    let announced = flags & 0x80 != 0;
    if announced {
        3 << ((flags & 0x07) + 1)
    } else {
        0
    }
}

/// Where the blocks of data starting at `at` end.
fn after_blocks(bytes: &[u8], mut at: usize) -> Option<usize> {
    loop {
        let size = usize::from(*bytes.get(at)?);
        at += 1 + size;
        if size == 0 {
            return Some(at);
        }
    }
}

fn gif_motion(bytes: &[u8]) -> Option<Motion> {
    let mut at = GIF_HEADER + colour_table(*bytes.get(10)?);
    let mut images = 0;
    loop {
        match *bytes.get(at)? {
            GIF_END => return (images == 1).then_some(Motion::Still),
            GIF_EXTENSION => at = after_blocks(bytes, at + 2)?,
            GIF_IMAGE if images == 1 => return Some(Motion::Animated),
            GIF_IMAGE => {
                images += 1;
                let table = colour_table(*bytes.get(at + 9)?);
                at = after_blocks(bytes, at + 11 + table)?;
            }
            _ => return None,
        }
    }
}

fn webp_motion(bytes: &[u8]) -> Option<Motion> {
    let end = length(u32::from_le_bytes(four(bytes, 4)?))?.checked_add(8)?;
    let chunks = bytes.get(..end)?;
    let mut at = 12;
    let mut images = 0;
    while at + 8 <= end {
        let kind = four(chunks, at)?;
        let size = length(u32::from_le_bytes(four(chunks, at + 4)?))?;
        let flags = chunks.get(at + 8).copied().unwrap_or_default();
        match &kind {
            b"ANIM" | b"ANMF" => return Some(Motion::Animated),
            b"VP8X" if flags & WEBP_ANIMATION_FLAG != 0 => return Some(Motion::Animated),
            b"VP8 " | b"VP8L" => images += 1,
            _ => {}
        }
        at = at
            .checked_add(8)?
            .checked_add(size)?
            .checked_add(size % 2)?;
    }
    (images == 1 && at == end).then_some(Motion::Still)
}

/// Reads whether a PNG, JPEG, GIF or WebP picture moves. A checker that is shown a moving picture
/// usually judges its first image only: take nothing but [`Motion::Still`] when what is shown has to
/// be what was checked.
#[must_use]
pub fn read_motion(bytes: &[u8]) -> Motion {
    let read = if bytes.starts_with(JPEG) {
        Some(Motion::Still)
    } else if bytes.starts_with(PNG) {
        png_motion(bytes)
    } else if bytes.starts_with(b"GIF8") {
        gif_motion(bytes)
    } else if bytes.starts_with(b"RIFF") && four(bytes, 8) == Some(*b"WEBP") {
        webp_motion(bytes)
    } else {
        None
    };
    read.unwrap_or(Motion::Unknown)
}
