// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

//! PostgreSQL's published advisory-lock key hashing, transcribed from the released source.
//!
//! PostgreSQL 19 §9.29.10 documents an advisory lock resource as "identified either by a single
//! 64-bit key value or two 32-bit key values (note that these two key spaces do not overlap)".
//! `hashtextextended(text, seed)` is the function a product calls in SQL to turn a name into a
//! 64-bit advisory key; the released implementation is `hashtextextended` in
//! `src/backend/access/hash/hashfunc.c`, which for a deterministic collation calls
//! `hash_any_extended(VARDATA_ANY(key), VARSIZE_ANY_EXHDR(key), PG_GETARG_INT64(1))`, and
//! `hash_bytes_extended` in `src/backend/common/hash/hashfn.c`.
//!
//! [`hash_bytes_extended`] is that algorithm, so a Rust product and a NestJS product derive the
//! identical key for the same name and seed, and one can verify the other with
//! `SELECT hashtextextended('name', seed)`. It is Bob Jenkins' lookup3 mixing over the UTF-8
//! bytes of the text, little-endian word order, which is what PostgreSQL uses on every supported
//! x86_64 and arm64 host. `hashtextextended` is not in the SQL reference tables, only in the
//! released C; that is recorded as a decision in `DRAFT-NOTES.md`.

/// The seed passed as the second argument of `hashtextextended(text, seed)`.
///
/// PostgreSQL mixes the seed only when it is non-zero: `hashfn.c` says "If the seed is non-zero,
/// use it to perturb the internal state", treating the seed as an extra 12-byte chunk. A caller
/// that wants one key space per database must pick one non-zero seed and record it, because seed
/// `0` is the unseeded hash.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Seed(u64);

impl Seed {
    /// The unseeded value. PostgreSQL skips the seed mixing for it.
    pub const ZERO: Self = Self(0);

    /// Wraps a seed without judging it. Choose one value per shared database and keep it in Git.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// The value PostgreSQL receives as `PG_GETARG_INT64(1)`.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    /// True when this seed produces the same key as omitting the seed mixing entirely.
    #[must_use]
    pub const fn is_unseeded(self) -> bool {
        self.0 == 0
    }
}

const GOLDEN: u32 = 0x9e37_79b9;
const INIT_BIAS: u32 = 3_923_095;

fn mix(a: &mut u32, b: &mut u32, c: &mut u32) {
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

fn final_mix(a: &mut u32, b: &mut u32, c: &mut u32) {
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

/// Adds the last 11 bytes the way the `!WORDS_BIGENDIAN` switch in `hash_bytes_extended` does.
/// Whole 4-byte words keep their positions: `a` takes the first word, `b` the second when at
/// least eight bytes remain, and `c` takes the bytes above the seventh with `c`'s low byte left
/// for the length.
fn tail(len: u32, bytes: &[u8], a: &mut u32, b: &mut u32, c: &mut u32) {
    if len >= 8 {
        *b = b.wrapping_add(u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]));
        *a = a.wrapping_add(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]));
        if len >= 9 {
            *c = c.wrapping_add(u32::from(bytes[8]) << 8);
        }
        if len >= 10 {
            *c = c.wrapping_add(u32::from(bytes[9]) << 16);
        }
        if len == 11 {
            *c = c.wrapping_add(u32::from(bytes[10]) << 24);
        }
        return;
    }
    if len >= 4 {
        *a = a.wrapping_add(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]));
    }
    if len == 5 {
        *b = b.wrapping_add(u32::from(bytes[4]));
    }
    if len == 6 {
        *b = b
            .wrapping_add(u32::from(bytes[5]) << 8)
            .wrapping_add(u32::from(bytes[4]));
    }
    if len == 7 {
        *b = b
            .wrapping_add(u32::from(bytes[6]) << 16)
            .wrapping_add(u32::from(bytes[5]) << 8)
            .wrapping_add(u32::from(bytes[4]));
    }
    if len == 1 {
        *a = a.wrapping_add(u32::from(bytes[0]));
    }
    if len == 2 {
        *a = a
            .wrapping_add(u32::from(bytes[1]) << 8)
            .wrapping_add(u32::from(bytes[0]));
    }
    if len == 3 {
        *a = a
            .wrapping_add(u32::from(bytes[2]) << 16)
            .wrapping_add(u32::from(bytes[1]) << 8)
            .wrapping_add(u32::from(bytes[0]));
    }
}

/// `hash_bytes_extended(k, keylen, seed)` from `src/backend/common/hash/hashfn.c`.
///
/// Returns the same `uint64` PostgreSQL computes, before the cast to `int8` that
/// `hashtextextended` performs. The seed enters as `a += (uint32)(seed >> 32)` and
/// `b += (uint32) seed`, exactly the published 12-byte-chunk treatment.
#[must_use]
pub fn hash_bytes_extended(bytes: &[u8], seed: u64) -> u64 {
    let mut len = bytes.len() as u32;
    let seed_mix = GOLDEN.wrapping_add(len).wrapping_add(INIT_BIAS);
    let (mut a, mut b, mut c) = (seed_mix, seed_mix, seed_mix);
    if seed != 0 {
        a = a.wrapping_add((seed >> 32) as u32);
        b = b.wrapping_add(seed as u32);
        mix(&mut a, &mut b, &mut c);
    }
    let mut offset = 0_usize;
    while len >= 12 {
        a = a.wrapping_add(u32::from_le_bytes([
            bytes[offset],
            bytes[offset + 1],
            bytes[offset + 2],
            bytes[offset + 3],
        ]));
        b = b.wrapping_add(u32::from_le_bytes([
            bytes[offset + 4],
            bytes[offset + 5],
            bytes[offset + 6],
            bytes[offset + 7],
        ]));
        c = c.wrapping_add(u32::from_le_bytes([
            bytes[offset + 8],
            bytes[offset + 9],
            bytes[offset + 10],
            bytes[offset + 11],
        ]));
        mix(&mut a, &mut b, &mut c);
        offset += 12;
        len -= 12;
    }
    tail(len, &bytes[offset..], &mut a, &mut b, &mut c);
    final_mix(&mut a, &mut b, &mut c);
    ((u64::from(b)) << 32) | u64::from(c)
}

/// `hashtextextended(text, seed)`: the 64-bit advisory key PostgreSQL would use for this name.
///
/// PostgreSQL hashes the bytes of the `text` argument (`VARSIZE_ANY_EXHDR`) and casts the unsigned
/// result to `int8`, so the key space is the whole signed 64-bit range. The text must be hashed
/// under a deterministic collation, which is what `COLLATE "C"` gives; the bytes here are UTF-8.
#[must_use]
pub fn hashtext_extended(text: &str, seed: Seed) -> i64 {
    hash_bytes_extended(text.as_bytes(), seed.get()) as i64
}
