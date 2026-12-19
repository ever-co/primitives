// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use serde::{Deserialize, Deserializer, Serialize, de::Error};
use serde_json::{Map, Number, Value};
use std::collections::BTreeMap;

/// An amount such as milliseconds or bytes. It is never negative.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Amount(Number);

impl Amount {
    #[must_use]
    pub fn get(&self) -> f64 {
        self.0.as_f64().unwrap_or_default()
    }
}

impl From<u64> for Amount {
    fn from(amount: u64) -> Self {
        Self(amount.into())
    }
}

impl<'de> Deserialize<'de> for Amount {
    fn deserialize<D: Deserializer<'de>>(source: D) -> Result<Self, D::Error> {
        let amount = Self(Number::deserialize(source)?);
        if amount.0.as_f64().is_some_and(|amount| amount >= 0.0) {
            Ok(amount)
        } else {
            Err(D::Error::custom("an amount is never negative"))
        }
    }
}

/// A block of the report. Every field may be missing, and fields that this crate does not know are kept.
macro_rules! block {
    ($(#[$doc:meta])* $name:ident { $($(#[$field_doc:meta])* $field:ident: $kind:ty,)+ }) => {
        $(#[$doc])*
        #[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
        #[serde(rename_all = "camelCase")]
        pub struct $name {
            $(
                $(#[$field_doc])*
                #[serde(skip_serializing_if = "Option::is_none")]
                pub $field: Option<$kind>,
            )+
            /// Fields that this crate does not know.
            #[serde(flatten)]
            pub other: Map<String, Value>,
        }
    };
}

block! {
    /// What a target offers for one type of need.
    OfferedNeed {
        available: bool,
        /// Engines of a database, such as `postgres`.
        engines: Vec<String>,
        /// The extensions of each engine.
        extensions: BTreeMap<String, Vec<String>>,
        /// The newest version of each engine. The engine of a cache is `redis`.
        versions: BTreeMap<String, String>,
        options: OfferedOptions,
        limits: BTreeMap<String, Amount>,
        /// Whether the data stays in the region: `kept`, `preferred` or `none`.
        region: String,
    }
}

block! {
    /// The values of each option that the target offers.
    OfferedOptions {
        consistency: Vec<String>,
        metric: Vec<String>,
        dead_letter: Vec<bool>,
        public: Vec<bool>,
    }
}

block! {
    /// Addresses that a target can give to an app.
    OfferedDomain {
        own: bool,
        wildcard: bool,
        free_address: bool,
    }
}

block! {
    /// What the plan of the target allows.
    OfferedPlan {
        name: String,
        workers: Amount,
        cpu_ms: Amount,
        requests_per_day: Amount,
        schedules: Amount,
        bundle_bytes: Amount,
        start_ms: Amount,
        memory_mb: Amount,
        timer_calls_per_minute: Amount,
    }
}

block! {
    /// How many static files an app may have, and how large one may be.
    OfferedAssets {
        files: Amount,
        file_bytes: Amount,
    }
}

block! {
    /// Which services of the platform work there.
    OfferedServices {
        /// Whether an app can send mail.
        mail: bool,
        /// Whether an app can get mail.
        mail_in: bool,
        event_retries: bool,
        websocket: String,
        request_body: String,
    }
}

/// What a target can do. What is not in the report is not offered, but a limit that is not in it does not
/// exist. Fields that this crate does not know are kept.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CapabilityReport {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// Kind of the target, such as `node`.
    pub kind: String,
    /// Forms that run there: `container`, `worker`, `static`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forms: Option<Vec<String>>,
    /// Forms beside which the target can run more containers for the same app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub helpers: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub needs: Option<BTreeMap<String, OfferedNeed>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<OfferedDomain>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan: Option<OfferedPlan>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assets: Option<OfferedAssets>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regions: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gradual_start: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub services: Option<OfferedServices>,
    /// Whether nobody can reach an app there without the platform.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private_network: Option<bool>,
    /// When the report was made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checked_at: Option<String>,
    /// Fields that this crate does not know.
    #[serde(flatten)]
    pub other: Map<String, Value>,
}
