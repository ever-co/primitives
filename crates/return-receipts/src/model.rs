// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use serde::{Deserialize, Deserializer, Serialize};
use std::fmt;

// Only accept named fields, including nested counts. Positional inputs could swap two strings.
macro_rules! record {
    ($name:ident, $remote:literal, { $($field:ident : $ty:ty,)* }) => {
        #[derive(Clone, Debug, Eq, PartialEq, Serialize)]
        #[serde(rename_all = "camelCase")]
        pub struct $name {
            $(pub $field: $ty,)*
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
                struct Named;
                impl<'de> serde::de::Visitor<'de> for Named {
                    type Value = $name;
                    fn expecting(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
                        out.write_str(concat!("an object with named fields for ", stringify!($name)))
                    }
                    fn visit_map<M: serde::de::MapAccess<'de>>(self, map: M) -> Result<Self::Value, M::Error> {
                        #[derive(Deserialize)]
                        #[serde(remote = $remote, rename_all = "camelCase")]
                        struct Fields {
                            $($field: $ty,)*
                        }
                        Fields::deserialize(serde::de::value::MapAccessDeserializer::new(map))
                    }
                }
                input.deserialize_map(Named)
            }
        }
    };
}

record!(ReturnCounts, "ReturnCounts", {
    id: String,
    received: String,
    damaged: String,
});
record!(ReturnLine, "ReturnLine", {
    id: String,
    requested: String,
    received: String,
    damaged: String,
});
record!(ReturnReceiptInput, "ReturnReceiptInput", {
    lines: Vec<ReturnLine>,
    deliveries: Vec<ReturnCounts>,
});

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ReceiptUpdate {
    pub id: String,
    pub received: String,
    pub damaged: String,
    pub outstanding: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ReturnReceiptPlan {
    pub updates: Vec<ReceiptUpdate>,
    pub accounted: String,
    pub outstanding: String,
}
