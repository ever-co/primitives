# Catalog publication

The JavaScript package `@ever-co/catalog-publication` and the Rust crate `ever-catalog-publication` share [these examples](vectors/publication.json). Inputs describe one product or one variant inside a scope the caller has already authorized. The functions perform no reads, writes or event delivery.

## Visibility

Provide the product's enabled flag, whether its lifecycle is active, a channel identifier, the product rows and **all** publication rows for the selected variant. Supply an empty variant set for product-only reads. Never use an empty array for missing or unverified data. Validate both sets even if visibility will be denied.

| First matching condition | Decision |
|---|---|
| Product disabled | `PRODUCT_DISABLED` |
| Lifecycle inactive | `PRODUCT_INACTIVE` |
| No active product row on this channel | `PRODUCT_UNPUBLISHED` |
| At least one variant row exists anywhere and no active variant row matches this channel | `VARIANT_UNPUBLISHED` |
| Otherwise | `LISTED` |

An empty variant set inherits the product gate. A single draft row on another channel ends inheritance. Only `ACTIVE` grants visibility. Dates are history, never a scheduling mechanism.

## Publication plans

Both modes accept an existing snapshot, changes for that same subject and an explicit time. A patch must name at least one channel and leaves unmentioned channels alone. A replacement removes every omitted channel. An empty replacement clears the set. Deleting the final variant restriction restores inheritance.

| Requested status | First publication time | Withdrawal time |
|---|---|---|
| `ACTIVE` | Keep the prior non-null time, else use the supplied first activation hint, else use the clock input | Clear |
| `DRAFT` or `ARCHIVED` | Keep the prior time, including null | Use the clock input |

A new draft has no first publication time. A publication at epoch zero retains that timestamp through later withdrawals. Each non-active write stamps the supplied time. An optional hint never replaces a recorded first activation. A host that needs history after deleting a row must retain it separately.

The upsert list follows request order and includes every requested channel. The removal list follows existing snapshot order. Validate the entire plan before applying any write. Read all rows, recheck scope and revision, write the changes and queue any events in the same transaction. Hosts that support no first activation override should omit the hint.

## Wire format and failures

Channel identifiers are nonempty Unicode scalar strings without whitespace or control characters. Equality is exact and case sensitive, without trimming or normalization. Each set contains at most one row per channel. Times are integer epoch milliseconds in the inclusive range ±9,007,199,254,740,991. A null historical time means unknown. A hint may be omitted or null. Check a supplied time even when a prior timestamp takes precedence.

| Error | Condition |
|---|---|
| `PUBLICATION_INVALID_CHANNEL` | Invalid channel identifier |
| `PUBLICATION_INVALID_STATUS` | Unknown status |
| `PUBLICATION_INVALID_TIME` | Invalid timestamp |
| `PUBLICATION_DUPLICATE_CHANNEL` | Repeated channel within one set |
| `PUBLICATION_EMPTY_PATCH` | No changes in patch mode |
| `PUBLICATION_INVALID_MODE` | Unknown plan mode |
| `PUBLICATION_INVALID_INPUT` | JavaScript received a malformed record, array or flag that the Rust types exclude |

In the shared examples, a listing is `[enabled, lifecycleActive, channelId, product, variant]`. Each status row is `[channelId, status]`. A plan is `[mode, now, current, changes]`. Existing rows append both timestamps to the status row. Changes may append the first activation hint. The expected result is a decision, an error code or `[upserts, removedChannelIds]`.
