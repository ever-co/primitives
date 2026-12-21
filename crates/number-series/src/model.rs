// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use serde::{Deserialize, Deserializer, Serialize, de::Error};

// Accept integral JSON numbers including 1.0, with the same range as a storage column.
fn integer<'de, D: Deserializer<'de>>(input: D) -> Result<u32, D::Error> {
    let n = f64::deserialize(input)?;
    if n.fract() != 0.0 || !(0.0..=f64::from(i32::MAX)).contains(&n) {
        return Err(D::Error::custom("expected a nonnegative 32-bit counter"));
    }
    Ok(n as u32)
}

// Explicit null means the counter predates its reset policy. A missing stamp is ambiguous.
fn stamp<'de, D: Deserializer<'de>>(input: D) -> Result<Option<String>, D::Error> {
    Option::<String>::deserialize(input)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum ResetPolicy {
    Never,
    Daily,
    Monthly,
    Yearly,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(tag = "action", rename_all = "lowercase")]
pub enum SeriesAction {
    Allocate,
    Reset,
    Advance {
        #[serde(deserialize_with = "integer")]
        target: u32,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeriesInput {
    pub active: bool,
    pub prefix: String,
    #[serde(deserialize_with = "integer")]
    pub padding: u32,
    #[serde(deserialize_with = "integer")]
    pub step: u32,
    pub policy: ResetPolicy,
    pub at: String,
    #[serde(deserialize_with = "integer")]
    pub next_value: u32,
    #[serde(deserialize_with = "stamp")]
    pub last_reset_at: Option<String>,
    #[serde(flatten)]
    pub action: SeriesAction,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Period {
    Unchanged,
    Started,
    Restarted,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeriesCounter {
    pub next_value: u32,
    pub last_reset_at: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Issued {
    pub value: u32,
    pub formatted: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct SeriesPlan {
    pub observed: SeriesCounter,
    pub replacement: SeriesCounter,
    pub period: Period,
    pub issued: Option<Issued>,
}
