// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::{OrderFulfillmentStatus, OrderPaymentStatus, OrderStatus};
use ever_money::{BigInt, Decimal};
use serde::{Deserialize, Serialize};
use std::fmt;

// Keep the field list in one place. As for transition contexts, require a map instead of a sequence.
macro_rules! facts {
    ($name:ident, $description:literal, { $($field:ident: $ty:ty),+ $(,)? }) => {
        #[doc = $description]
        #[derive(Clone, Debug, Eq, PartialEq, Serialize)]
        #[serde(rename_all = "camelCase")]
        pub struct $name {
            $(pub $field: $ty),+
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
                struct NamedFacts;
                impl<'de> serde::de::Visitor<'de> for NamedFacts {
                    type Value = $name;

                    fn expecting(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
                        out.write_str($description)
                    }

                    fn visit_map<M: serde::de::MapAccess<'de>>(
                        self, map: M,
                    ) -> Result<Self::Value, M::Error> {
                        #[derive(Deserialize)]
                        #[serde(rename_all = "camelCase")]
                        struct Fields {
                            $($field: $ty),+
                        }
                        let fields = Fields::deserialize(serde::de::value::MapAccessDeserializer::new(map))?;
                        Ok($name { $($field: fields.$field),+ })
                    }
                }
                input.deserialize_map(NamedFacts)
            }
        }
    };
}

facts!(OrderPaymentFacts, "Payment totals and attempts from one order revision.", {
    order_status: OrderStatus,
    grand_total: String,
    credit_total: String,
    authorized: String,
    voided: String,
    captured: String,
    refunded: String,
    has_requires_more_session: bool,
    has_pending_session: bool,
    has_failed_attempt: bool,
});

facts!(OrderFulfillmentFacts, "Cumulative line quantities in a common unit from one order revision.", {
    order_status: OrderStatus,
    ordered_quantity: String,
    written_off_quantity: String,
    dismissed_quantity: String,
    fulfilled_quantity: String,
    received_return_quantity: String,
});

/// Identifies the rejected decimal field without retaining its value.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidOrderFact {
    pub field: &'static str,
}

impl InvalidOrderFact {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        "ORDER_INVALID_INPUT"
    }
}

impl fmt::Display for InvalidOrderFact {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{}: {}", self.code(), self.field)
    }
}

impl std::error::Error for InvalidOrderFact {}

fn decimal(text: &str, field: &'static str) -> Result<Decimal, InvalidOrderFact> {
    text.parse().map_err(|_| InvalidOrderFact { field })
}

/// Classify payments without rounding or selecting ledger entries.
pub fn derive_order_payment_status(
    facts: &OrderPaymentFacts,
) -> Result<OrderPaymentStatus, InvalidOrderFact> {
    use OrderPaymentStatus::*;
    let payable = decimal(&facts.grand_total, "grandTotal")?
        .subtract(&decimal(&facts.credit_total, "creditTotal")?);
    let authorization =
        decimal(&facts.authorized, "authorized")?.subtract(&decimal(&facts.voided, "voided")?);
    let captured = decimal(&facts.captured, "captured")?;
    let refunded = decimal(&facts.refunded, "refunded")?;
    let zero = BigInt::from(0);
    if captured.units() == &zero {
        if facts.order_status == OrderStatus::Canceled {
            return Ok(Canceled);
        }
        if authorization.units() > &zero && payable.units() > &zero {
            return Ok(if authorization.compare(&payable).is_lt() {
                PartiallyAuthorized
            } else {
                Authorized
            });
        }
        if authorization.units() == &zero
            && facts.has_failed_attempt
            && matches!(
                facts.order_status,
                OrderStatus::Pending | OrderStatus::RequiresAction
            )
        {
            return Ok(Failed);
        }
    } else if captured.units() > &zero {
        if refunded.units() > &zero {
            return Ok(if refunded.compare(&captured).is_lt() {
                PartiallyRefunded
            } else {
                Refunded
            });
        }
        if payable.units() > &zero {
            return Ok(if captured.compare(&payable).is_lt() {
                PartiallyCaptured
            } else {
                Captured
            });
        }
    }
    Ok(
        if facts.has_requires_more_session || facts.has_pending_session {
            Awaiting
        } else {
            NotPaid
        },
    )
}

/// Classify fulfillment after write-offs and dismissals, with received returns taking priority.
pub fn derive_order_fulfillment_status(
    facts: &OrderFulfillmentFacts,
) -> Result<OrderFulfillmentStatus, InvalidOrderFact> {
    use OrderFulfillmentStatus::*;
    let target = decimal(&facts.ordered_quantity, "orderedQuantity")?
        .subtract(&decimal(&facts.written_off_quantity, "writtenOffQuantity")?)
        .subtract(&decimal(&facts.dismissed_quantity, "dismissedQuantity")?);
    let fulfilled = decimal(&facts.fulfilled_quantity, "fulfilledQuantity")?;
    let received = decimal(&facts.received_return_quantity, "receivedReturnQuantity")?;
    let zero = BigInt::from(0);
    if facts.order_status == OrderStatus::Canceled {
        return Ok(Canceled);
    }
    if received.units() > &zero {
        return Ok(
            if target.units() > &zero && received.compare(&target).is_ge() {
                Returned
            } else {
                PartiallyReturned
            },
        );
    }
    if target.units() == &zero || (target.units() > &zero && fulfilled.compare(&target).is_ge()) {
        return Ok(Fulfilled);
    }
    Ok(if fulfilled.units() > &zero {
        PartiallyFulfilled
    } else {
        NotFulfilled
    })
}
