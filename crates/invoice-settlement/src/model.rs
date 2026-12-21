// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use serde::{Deserialize, Deserializer, Serialize};
use std::fmt;

// Only accept named fields, including nested postings. Positional inputs could swap two strings.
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

record!(InvoiceCurrency, "InvoiceCurrency", {
    currency: String,
    currency_decimals: u32,
});
record!(InvoicePosting, "InvoicePosting", {
    currency: String,
    amount: String,
});
record!(InvoiceInput, "InvoiceInput", {
    currency: String,
    currency_decimals: u32,
    total: String,
    payments: Vec<InvoicePosting>,
});

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum InvoiceState {
    Open,
    Settled,
    Overpaid,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceBalance {
    pub currency: String,
    pub rounded_total: String,
    pub net_paid: String,
    pub amount_due: String,
    pub credit: String,
    pub state: InvoiceState,
}
