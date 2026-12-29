# ever-order-lifecycle

Plan one guarded order change from a trusted snapshot. The host checks authorization, supplies time and protects the write with a revision check.

```rust
use ever_order_lifecycle::{
    OrderActor, OrderFulfillmentStatus, OrderPaymentStatus, OrderStatus,
    OrderTransitionContext, TimestampField, plan_order_transition,
};

let context = OrderTransitionContext {
    actor: OrderActor::Staff,
    payment_status: OrderPaymentStatus::Captured,
    fulfillment_status: OrderFulfillmentStatus::Fulfilled,
    has_capture: true,
    has_shipped: true,
    is_settled: true,
    has_open_approval: false,
};
let plan = plan_order_transition(OrderStatus::Confirmed, OrderStatus::Completed, context)?;
assert_eq!(plan.timestamp_field, Some(TimestampField::CompletedAt));
# Ok::<(), ever_order_lifecycle::TransitionDenied>(())
```

Check structural choices with `order_successors`. Use `can_transition_order` for the decision on current facts. Decode and validate the inputs before calling. The [shared specification](../../spec/order-lifecycle/README.md) lists the transition rules.

Use `derive_order_payment_status` and `derive_order_fulfillment_status` to classify exact totals from the same authorized snapshot. Supply decimal strings. Keep transaction selection and settlement in the host.

```rust
use ever_order_lifecycle::{OrderPaymentFacts, OrderPaymentStatus, OrderStatus, derive_order_payment_status};

let facts = OrderPaymentFacts {
    order_status: OrderStatus::Pending,
    grand_total: "0.3".into(),
    credit_total: "0.1".into(),
    authorized: "0".into(),
    voided: "0".into(),
    captured: "0.2".into(),
    refunded: "0".into(),
    has_requires_more_session: false,
    has_pending_session: false,
    has_failed_attempt: false,
};
assert_eq!(derive_order_payment_status(&facts), Ok(OrderPaymentStatus::Captured));
```
