// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use std::fmt;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SlugProfile {
    Compact,
    Separated,
    Identifier,
    Fold,
    International,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SlugViolation {
    TooShort,
    TooLong,
    Character,
    Edge,
    Repeated,
}

impl SlugViolation {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TooShort => "too_short",
            Self::TooLong => "too_long",
            Self::Character => "character",
            Self::Edge => "edge",
            Self::Repeated => "repeated",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SlugError;

impl SlugError {
    #[must_use]
    pub const fn code(self) -> &'static str {
        "VALIDATION_FAILED"
    }
}

impl fmt::Display for SlugError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for SlugError {}

fn transliteration(c: char) -> Option<&'static str> {
    Some(match c {
        'а' | 'ъ' | 'α' => "a",
        'б' => "b",
        'в' | 'β' => "v",
        'г' | 'ґ' | 'γ' => "g",
        'д' | 'δ' => "d",
        'ђ' => "dj",
        'е' | 'э' | 'ε' => "e",
        'ё' => "yo",
        'є' => "ye",
        'ж' => "zh",
        'з' | 'ζ' => "z",
        'ѕ' | 'џ' => "dz",
        'и' | 'і' | 'η' | 'ι' => "i",
        'ї' => "yi",
        'й' | 'ы' | 'υ' => "y",
        'ј' => "j",
        'к' | 'κ' => "k",
        'л' | 'λ' => "l",
        'љ' => "lj",
        'м' | 'μ' => "m",
        'н' | 'ν' => "n",
        'њ' => "nj",
        'о' | 'ο' | 'ω' => "o",
        'п' | 'π' => "p",
        'р' | 'ρ' => "r",
        'с' | 'σ' | 'ς' => "s",
        'т' | 'τ' => "t",
        'ћ' => "c",
        'у' | 'ў' => "u",
        'ф' | 'φ' => "f",
        'х' => "h",
        'ц' => "ts",
        'ч' | 'χ' => "ch",
        'ш' => "sh",
        'щ' => "sht",
        'ь' => "",
        'ю' => "yu",
        'я' => "ya",
        'θ' => "th",
        'ξ' => "x",
        'ψ' => "ps",
        _ => return None,
    })
}

fn whitespace(c: char) -> bool {
    c == '\u{feff}' || (c != '\u{85}' && c.is_whitespace())
}

/// Keep the profile that produced a stored spelling. Results may be empty.
#[must_use]
pub fn slugify(input: &str, profile: SlugProfile) -> String {
    use SlugProfile::{Compact, Fold, Identifier, International, Separated};
    let text = match profile {
        Fold => input.nfkd().collect::<String>().to_lowercase(),
        International => input
            .nfkd()
            .filter(|c| !is_combining_mark(*c))
            .collect::<String>()
            .to_lowercase(),
        Compact | Separated | Identifier => input.to_lowercase(),
    };
    let text = if profile == Fold {
        text.trim_matches(whitespace)
    } else {
        &text
    };
    let mut out = String::new();
    let mut pending = false;
    for c in text.chars() {
        let mapped = if profile == International {
            transliteration(c)
        } else {
            None
        };
        if mapped == Some("") {
            continue;
        }
        if mapped.is_some()
            || c.is_ascii_lowercase()
            || c.is_ascii_digit()
            || (profile == Fold && c == '_')
        {
            if pending {
                out.push('-');
            }
            if let Some(value) = mapped {
                out.push_str(value);
            } else {
                out.push(c);
            }
            pending = false;
        } else if c == '-'
            || whitespace(c)
            || matches!(profile, International | Identifier)
            || (c == '_' && profile == Separated)
        {
            pending = !out.is_empty() || profile == Fold;
        }
    }
    if pending && profile == Fold {
        out.push('-');
    }
    out
}

fn valid_bound(n: usize) -> bool {
    (1..=9_007_199_254_740_991_u64).contains(&(n as u64))
}

/// Validate strict ASCII segments. Length checks count UTF-16 code units first.
pub fn slug_violation(
    value: &str,
    min: usize,
    max: usize,
) -> Result<Option<SlugViolation>, SlugError> {
    if !valid_bound(min) || !valid_bound(max) || max < min {
        return Err(SlugError);
    }
    let units = value.encode_utf16().count();
    Ok(if units < min {
        Some(SlugViolation::TooShort)
    } else if units > max {
        Some(SlugViolation::TooLong)
    } else if !value
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        Some(SlugViolation::Character)
    } else if value.starts_with('-') || value.ends_with('-') {
        Some(SlugViolation::Edge)
    } else if value.contains("--") {
        Some(SlugViolation::Repeated)
    } else {
        None
    })
}

/// Truncate a strict ASCII slug, dropping a hyphen when the cut falls on a boundary.
pub fn truncate_slug(value: &str, max: usize) -> Result<&str, SlugError> {
    if !valid_bound(max) || (!value.is_empty() && slug_violation(value, 1, value.len())?.is_some())
    {
        return Err(SlugError);
    }
    let prefix = &value[..max.min(value.len())];
    Ok(prefix.strip_suffix('-').unwrap_or(prefix))
}

/// FNV-1a over Unicode scalar values. A stable fallback does not guarantee uniqueness.
#[must_use]
pub fn slug_hash(value: &str) -> String {
    let mut hash: u32 = 2166136261;
    for c in value.chars() {
        hash ^= u32::from(c);
        hash = hash.wrapping_mul(16777619);
    }
    let mut digits = [0u8; 7];
    for digit in digits.iter_mut().rev() {
        *digit = b"0123456789abcdefghijklmnopqrstuvwxyz"[(hash % 36) as usize];
        hash /= 36;
    }
    digits.into_iter().map(char::from).collect()
}
