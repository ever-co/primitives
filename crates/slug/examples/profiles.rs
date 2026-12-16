// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_slug::{SlugProfile, slugify};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    use SlugProfile::{Compact, Fold, Identifier, International, Separated};
    let profiles = [Compact, Separated, Identifier, Fold, International];
    let mut out = io::stdout().lock();
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let input = format!("a{c}b");
        let results = profiles.map(|profile| slugify(&input, profile));
        // Omit the ordinary punctuation result to keep probe output bounded.
        if results != ["ab", "ab", "a-b", "ab", "a-b"] {
            writeln!(out, "{:04X}\t{}", u32::from(c), results.join("\t"))?;
        }
    }
    out.flush()
}
