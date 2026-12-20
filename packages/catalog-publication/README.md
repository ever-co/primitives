# @ever-co/catalog-publication

Decide whether a product or variant can appear on a channel. Prepare changes without writing rows or reading a clock.

```ts
import { listingDecision, planPublications } from '@ever-co/catalog-publication';

const live = planPublications([], [{ channelId: 'shop', status: 'ACTIVE' }], 'patch', 100);
const decision = listingDecision({
  channelId: 'shop',
  enabled: true,
  lifecycleActive: true,
  product: live.upserts,
  variant: [{ channelId: 'counter', status: 'ACTIVE' }]
});
// decision is 'VARIANT_UNPUBLISHED'. The variant only lists at the counter.
```

Pass every channel for the variant. Filtering to one channel before this call can incorrectly turn a restriction into inheritance. Resolve ownership and permissions before calling. Apply the complete plan under the same transaction and revision check as the read. A listing decision says nothing about price, stock or payment.

The [shared contract](../../spec/catalog-publication/README.md) defines timestamps, validation and replacement behavior.
