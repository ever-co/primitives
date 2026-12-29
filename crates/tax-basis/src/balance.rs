// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::TaxError;
use num_bigint::{BigInt, BigUint, Sign};
use serde::{Deserialize, Serialize};

/// Signed, unrounded share of document tax in minor units.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
pub struct TaxUnitShare {
    pub numerator: String,
    pub denominator: String,
    /// Additional whole units the line can take. None means unlimited.
    pub room: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
pub struct TaxShareBalance {
    pub parts: Vec<String>,
    /// Signed gap left when no eligible line can absorb the rest.
    pub unassigned: String,
}

struct Line {
    index: usize,
    sign: Sign,
    remainder: BigUint,
    denominator: BigUint,
    room: Option<BigUint>,
}

fn integer(text: &str) -> Result<BigInt, TaxError> {
    let n: BigInt = text.parse().map_err(|_| TaxError::InvalidInput)?;
    if n.to_string() != text {
        return Err(TaxError::InvalidInput);
    }
    Ok(n)
}

fn natural(text: &str) -> Result<BigUint, TaxError> {
    integer(text)?.to_biguint().ok_or(TaxError::InvalidInput)
}

/// Reconcile exact shares to the total already rounded by the caller.
pub fn balance_tax_shares(
    rounded_total: &str,
    shares: &[TaxUnitShare],
) -> Result<TaxShareBalance, TaxError> {
    let mut gap = integer(rounded_total)?;
    let mut parts = Vec::with_capacity(shares.len());
    let mut ranked = Vec::with_capacity(shares.len());
    for (index, share) in shares.iter().enumerate() {
        let n = integer(&share.numerator)?;
        let d = natural(&share.denominator)?;
        if d == BigUint::default() {
            return Err(TaxError::InvalidInput);
        }
        let whole = &n / BigInt::from(d.clone());
        gap -= &whole;
        parts.push(whole);
        ranked.push(Line {
            index,
            sign: n.sign(),
            remainder: n.magnitude() % &d,
            denominator: d,
            room: share.room.as_deref().map(natural).transpose()?,
        });
    }

    let direction = gap.sign();
    ranked.retain(|line| direction != Sign::NoSign && line.sign == direction);
    ranked.sort_unstable_by(|a, b| {
        (&b.remainder * &a.denominator)
            .cmp(&(&a.remainder * &b.denominator))
            .then_with(|| parts[b.index].magnitude().cmp(parts[a.index].magnitude()))
            .then_with(|| a.index.cmp(&b.index))
    });
    let mut balance = gap.into_parts().1;
    let mut active = ranked.len();
    // Subtract only the saturated lines. The remaining lines share all complete
    // passes equally, then priority decides the last incomplete pass.
    let mut caps: Vec<_> = ranked
        .iter()
        .filter_map(|line| line.room.as_ref())
        .collect();
    caps.sort_unstable();
    for cap in caps {
        if cap * active > balance {
            break;
        }
        balance -= cap;
        active -= 1;
    }
    let (rounds, mut extra) = if active == 0 {
        (BigUint::default(), BigUint::default())
    } else {
        (&balance / active, &balance % active)
    };
    for line in ranked {
        let count = match line.room {
            Some(cap) if active == 0 || cap <= rounds => cap,
            _ if extra != BigUint::default() => {
                extra -= 1u8;
                &rounds + 1u8
            }
            _ => rounds.clone(),
        };
        parts[line.index] += BigInt::from_biguint(direction, count);
    }
    Ok(TaxShareBalance {
        parts: parts.iter().map(ToString::to_string).collect(),
        unassigned: if active == 0 {
            BigInt::from_biguint(direction, balance).to_string()
        } else {
            "0".into()
        },
    })
}
