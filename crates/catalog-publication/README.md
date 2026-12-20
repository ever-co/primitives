# ever-catalog-publication

Compute product and variant visibility from a complete, scoped set of channel rows. Plan changes without a clock, network connection or database.

```rust
use ever_catalog_publication::{ChannelStatus, ListingDecision, ListingInput, PublicationStatus, listing_decision};

let product = [ChannelStatus { channel_id: "store", status: PublicationStatus::Active }];
let decision = listing_decision(ListingInput {
    enabled: true, lifecycle_active: true, channel_id: "store", product: &product, variant: &[],
})?;
assert_eq!(decision, ListingDecision::Listed);
# Ok::<(), ever_catalog_publication::PublicationError>(())
```

Pass every channel for the variant. Filtering to one channel before this call can incorrectly turn a restriction into inheritance. Resolve ownership and permissions before calling. Apply the complete plan under the same transaction and revision check as the read. A listing decision says nothing about price, stock or payment.

See the [shared contract](../../spec/catalog-publication/README.md) for wire inputs and examples.
