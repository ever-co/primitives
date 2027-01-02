// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use serde::{Deserialize, Serialize};
use std::fmt;

mod facts;
pub use facts::{
    InvalidOrderFact, OrderFulfillmentFacts, OrderPaymentFacts, derive_order_fulfillment_status,
    derive_order_payment_status,
};

// JSON labels must be strings. Serde's default enum decoder also accepts tagged objects.
macro_rules! labels {
    ($name:ident { $($item:ident => $label:literal),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
        pub enum $name {
            $(#[serde(rename = $label)] $item),+
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
                match String::deserialize(input)?.as_str() {
                    $($label => Ok(Self::$item),)+
                    _ => Err(serde::de::Error::custom(concat!("invalid ", stringify!($name)))),
                }
            }
        }
    };
}

labels!(OrderStatus {
    Draft => "DRAFT",
    Pending => "PENDING",
    RequiresAction => "REQUIRES_ACTION",
    Confirmed => "CONFIRMED",
    Processing => "PROCESSING",
    Completed => "COMPLETED",
    Canceled => "CANCELED",
    Archived => "ARCHIVED",
});

labels!(OrderActor {
    Staff => "STAFF",
    System => "SYSTEM",
    Customer => "CUSTOMER",
    Provider => "PROVIDER",
});

labels!(OrderPaymentStatus {
    NotPaid => "NOT_PAID",
    Awaiting => "AWAITING",
    Authorized => "AUTHORIZED",
    PartiallyAuthorized => "PARTIALLY_AUTHORIZED",
    PartiallyCaptured => "PARTIALLY_CAPTURED",
    Captured => "CAPTURED",
    PartiallyRefunded => "PARTIALLY_REFUNDED",
    Refunded => "REFUNDED",
    Canceled => "CANCELED",
    Failed => "FAILED",
});

labels!(OrderFulfillmentStatus {
    NotFulfilled => "NOT_FULFILLED",
    PartiallyFulfilled => "PARTIALLY_FULFILLED",
    Fulfilled => "FULFILLED",
    PartiallyReturned => "PARTIALLY_RETURNED",
    Returned => "RETURNED",
    Canceled => "CANCELED",
});

/// Facts from one trusted order revision.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderTransitionContext {
    pub actor: OrderActor,
    pub payment_status: OrderPaymentStatus,
    pub fulfillment_status: OrderFulfillmentStatus,
    pub has_capture: bool,
    pub has_shipped: bool,
    pub is_settled: bool,
    pub has_open_approval: bool,
}

// Require named facts. The default struct decoder also accepts a sequence in declaration order.
impl<'de> Deserialize<'de> for OrderTransitionContext {
    fn deserialize<D: serde::Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        struct NamedFacts;

        impl<'de> serde::de::Visitor<'de> for NamedFacts {
            type Value = OrderTransitionContext;

            fn expecting(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
                out.write_str("an object containing order transition facts")
            }

            fn visit_map<M: serde::de::MapAccess<'de>>(
                self,
                map: M,
            ) -> Result<Self::Value, M::Error> {
                #[derive(Deserialize)]
                #[serde(remote = "OrderTransitionContext", rename_all = "camelCase")]
                struct Fields {
                    actor: OrderActor,
                    payment_status: OrderPaymentStatus,
                    fulfillment_status: OrderFulfillmentStatus,
                    has_capture: bool,
                    has_shipped: bool,
                    is_settled: bool,
                    has_open_approval: bool,
                }

                Fields::deserialize(serde::de::value::MapAccessDeserializer::new(map))
            }
        }

        input.deserialize_map(NamedFacts)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TimestampField {
    PlacedAt,
    CompletedAt,
    CanceledAt,
}

/// A status and the optional field for the host to timestamp.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderTransition {
    pub status: OrderStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp_field: Option<TimestampField>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TransitionDenied {
    pub from: OrderStatus,
    pub to: OrderStatus,
}

impl TransitionDenied {
    #[must_use]
    pub const fn code(self) -> &'static str {
        "ORDER_STATUS_TRANSITION_INVALID"
    }
}

impl fmt::Display for TransitionDenied {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for TransitionDenied {}

/// Return structural successors before applying the destination guard.
#[must_use]
pub const fn order_successors(from: OrderStatus) -> &'static [OrderStatus] {
    use OrderStatus::*;
    match from {
        Draft => &[Draft, Pending, Canceled],
        Pending => &[Confirmed, RequiresAction, Canceled],
        RequiresAction => &[Pending, Confirmed, Canceled],
        Confirmed => &[Processing, RequiresAction, Completed, Canceled],
        Processing => &[RequiresAction, Completed, Canceled],
        Completed | Canceled => &[Archived],
        Archived => &[],
    }
}

#[must_use]
pub fn can_transition_order(
    from: OrderStatus,
    to: OrderStatus,
    context: OrderTransitionContext,
) -> bool {
    use OrderStatus::*;
    if !order_successors(from).contains(&to) {
        return false;
    }
    match to {
        Pending => !context.has_capture,
        Confirmed => {
            !context.has_open_approval
                && matches!(
                    context.payment_status,
                    OrderPaymentStatus::NotPaid
                        | OrderPaymentStatus::Authorized
                        | OrderPaymentStatus::Captured
                )
        }
        Completed => context.is_settled,
        Canceled => {
            !context.has_shipped
                && !matches!(
                    context.fulfillment_status,
                    OrderFulfillmentStatus::PartiallyReturned | OrderFulfillmentStatus::Returned
                )
        }
        Archived => matches!(context.actor, OrderActor::Staff | OrderActor::System),
        Draft | Processing | RequiresAction => true,
    }
}

/// Select one move using the host's snapshot, without reading a clock or changing the order.
pub fn plan_order_transition(
    from: OrderStatus,
    to: OrderStatus,
    context: OrderTransitionContext,
) -> Result<OrderTransition, TransitionDenied> {
    if !can_transition_order(from, to, context) {
        return Err(TransitionDenied { from, to });
    }
    let timestamp_field = match to {
        OrderStatus::Pending => Some(TimestampField::PlacedAt),
        OrderStatus::Completed => Some(TimestampField::CompletedAt),
        OrderStatus::Canceled => Some(TimestampField::CanceledAt),
        _ => None,
    };
    Ok(OrderTransition {
        status: to,
        timestamp_field,
    })
}
