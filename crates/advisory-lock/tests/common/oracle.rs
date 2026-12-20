// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

//! Shared independent oracle: a literal transliteration of PostgreSQL's
//! `hash_bytes_extended` from `src/backend/common/hash/hashfn.c`, written case by case so it is not
//! a copy of the crate's grouped form. `pg_semantics.rs` checks the crate against it and
//! `vectors.rs` checks the published vectors against it, so neither the crate nor the generated
//! `spec/advisory-lock/vectors/keys.json` is its own authority.

#![allow(dead_code)]

/// Independent transliteration of `hash_bytes_extended` from `src/backend/common/hash/hashfn.c`.
///
/// Deliberately literal: the 12-byte loop, then the `switch (len)` fallthrough chain written out
/// case by case instead of the grouped form the crate uses.
pub fn oracle_hash(key: &[u8], seed: u64) -> u64 {
    let mut k = key.to_vec();
    let mut len = k.len() as i64;

    let mut a: u32 = 0x9e37_79b9u32
        .wrapping_add(len as u32)
        .wrapping_add(3_923_095);
    let mut b = a;
    let mut c = a;

    if seed != 0 {
        a = a.wrapping_add(((seed >> 32) & 0xFFFF_FFFF) as u32);
        b = b.wrapping_add((seed & 0xFFFF_FFFF) as u32);
        oracle_mix(&mut a, &mut b, &mut c);
    }

    while len >= 12 {
        a = a.wrapping_add(read_word(&k, 0));
        b = b.wrapping_add(read_word(&k, 4));
        c = c.wrapping_add(read_word(&k, 8));
        oracle_mix(&mut a, &mut b, &mut c);
        k = k[12..].to_vec();
        len -= 12;
    }

    // `switch (len)` with `pg_fallthrough`, written as explicit chains.
    match len {
        11 => {
            c = c.wrapping_add(u32::from(k[10]) << 24);
            c = c.wrapping_add(u32::from(k[9]) << 16);
            c = c.wrapping_add(u32::from(k[8]) << 8);
            b = b.wrapping_add(read_word(&k, 4));
            a = a.wrapping_add(read_word(&k, 0));
        }
        10 => {
            c = c.wrapping_add(u32::from(k[9]) << 16);
            c = c.wrapping_add(u32::from(k[8]) << 8);
            b = b.wrapping_add(read_word(&k, 4));
            a = a.wrapping_add(read_word(&k, 0));
        }
        9 => {
            c = c.wrapping_add(u32::from(k[8]) << 8);
            b = b.wrapping_add(read_word(&k, 4));
            a = a.wrapping_add(read_word(&k, 0));
        }
        8 => {
            b = b.wrapping_add(read_word(&k, 4));
            a = a.wrapping_add(read_word(&k, 0));
        }
        7 => {
            b = b.wrapping_add(u32::from(k[6]) << 16);
            b = b.wrapping_add(u32::from(k[5]) << 8);
            b = b.wrapping_add(u32::from(k[4]));
            a = a.wrapping_add(read_word(&k, 0));
        }
        6 => {
            b = b.wrapping_add(u32::from(k[5]) << 8);
            b = b.wrapping_add(u32::from(k[4]));
            a = a.wrapping_add(read_word(&k, 0));
        }
        5 => {
            b = b.wrapping_add(u32::from(k[4]));
            a = a.wrapping_add(read_word(&k, 0));
        }
        4 => {
            a = a.wrapping_add(read_word(&k, 0));
        }
        3 => {
            a = a.wrapping_add(u32::from(k[2]) << 16);
            a = a.wrapping_add(u32::from(k[1]) << 8);
            a = a.wrapping_add(u32::from(k[0]));
        }
        2 => {
            a = a.wrapping_add(u32::from(k[1]) << 8);
            a = a.wrapping_add(u32::from(k[0]));
        }
        1 => {
            a = a.wrapping_add(u32::from(k[0]));
        }
        _ => {}
    }

    oracle_final(&mut a, &mut b, &mut c);
    ((u64::from(b)) << 32) | u64::from(c)
}

pub fn read_word(k: &[u8], at: usize) -> u32 {
    u32::from(k[at])
        | (u32::from(k[at + 1]) << 8)
        | (u32::from(k[at + 2]) << 16)
        | (u32::from(k[at + 3]) << 24)
}

/// PostgreSQL's `mix()` step, with its `rot(x, k)` macro spelled as `rotate_left`.
pub fn oracle_mix(a: &mut u32, b: &mut u32, c: &mut u32) {
    *a = a.wrapping_sub(*c);
    *a ^= c.rotate_left(4);
    *c = c.wrapping_add(*b);
    *b = b.wrapping_sub(*a);
    *b ^= a.rotate_left(6);
    *a = a.wrapping_add(*c);
    *c = c.wrapping_sub(*b);
    *c ^= b.rotate_left(8);
    *b = b.wrapping_add(*a);
    *a = a.wrapping_sub(*c);
    *a ^= c.rotate_left(16);
    *c = c.wrapping_add(*b);
    *b = b.wrapping_sub(*a);
    *b ^= a.rotate_left(19);
    *a = a.wrapping_add(*c);
    *c = c.wrapping_sub(*b);
    *c ^= b.rotate_left(4);
    *b = b.wrapping_add(*a);
}

/// PostgreSQL's `final()` step, with its `rot(x, k)` macro spelled as `rotate_left`.
pub fn oracle_final(a: &mut u32, b: &mut u32, c: &mut u32) {
    *c ^= *b;
    *c = c.wrapping_sub(b.rotate_left(14));
    *a ^= *c;
    *a = a.wrapping_sub(c.rotate_left(11));
    *b ^= *a;
    *b = b.wrapping_sub(a.rotate_left(25));
    *c ^= *b;
    *c = c.wrapping_sub(b.rotate_left(16));
    *a ^= *c;
    *a = a.wrapping_sub(c.rotate_left(4));
    *b ^= *a;
    *b = b.wrapping_sub(a.rotate_left(14));
    *c ^= *b;
    *c = c.wrapping_sub(b.rotate_left(24));
}
