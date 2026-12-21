// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use serde::{Deserialize, Deserializer, Serialize};
use std::fmt;

// Omission is different from an explicit null, particularly for an empty order ledger.
fn present<'de, T: Deserialize<'de>, D: Deserializer<'de>>(
    input: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(input).map(Some)
}

// Keep the wire format object-only at every level. A positional array could silently
// exchange the owner and the amount, or shift an optional field.
macro_rules! record {
    ($name:ident, $remote:literal, { $($field:ident : $ty:ty,)* } $(, { $($opt:ident : $inner:ty,)* })?) => {
        #[derive(Clone, Debug, Eq, PartialEq, Serialize)]
        #[serde(rename_all = "camelCase")]
        pub struct $name {
            $(pub $field: $ty,)*
            $($(#[serde(skip_serializing_if = "Option::is_none")]
            pub $opt: Option<$inner>,)*)?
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
                            $($(#[serde(default, deserialize_with = "present")]
                            $opt: Option<$inner>,)*)?
                        }
                        Fields::deserialize(serde::de::value::MapAccessDeserializer::new(map))
                    }
                }
                input.deserialize_map(Named)
            }
        }
    };
}

record!(CartPriceLine, "CartPriceLine", {
    id: String,
    quantity: String,
    unit_price: String,
    is_tax_inclusive: bool,
});

record!(CartShippingMethod, "CartShippingMethod", {
    id: String,
    amount: String,
    is_tax_inclusive: bool,
});

record!(CartAdjustment, "CartAdjustment", {
    owner_id: String,
    amount: String,
}, {
    net_amount: String,
});

record!(CartTaxLine, "CartTaxLine", {
    owner_id: String,
    amount: String,
});

record!(CartTransaction, "CartTransaction", {
    r#type: String,
    amount: String,
});

record!(CartTotalsInput, "CartTotalsInput", {
    currency: String,
    currency_decimals: i32,
    lines: Vec<CartPriceLine>,
    shipping_methods: Vec<CartShippingMethod>,
    line_adjustments: Vec<CartAdjustment>,
    shipping_adjustments: Vec<CartAdjustment>,
    line_tax_lines: Vec<CartTaxLine>,
    shipping_tax_lines: Vec<CartTaxLine>,
}, {
    document_adjustments: Vec<CartAdjustment>,
    credit_lines: Vec<String>,
    transactions: Vec<CartTransaction>,
});

record!(CartTotals, "CartTotals", {
    currency: String,
    currency_decimals: i32,
    item_subtotal: String,
    item_discount_total: String,
    item_tax_total: String,
    shipping_subtotal: String,
    shipping_discount_total: String,
    shipping_tax_total: String,
    discount_total: String,
    tax_total: String,
    grand_total: String,
}, {
    credit_total: String,
    paid_total: String,
    refunded_total: String,
    outstanding_total: String,
});
