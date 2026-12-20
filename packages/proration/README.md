# @ever-co/proration

Calculate the unused part of a billing period when a recurring price changes. Supply the actual duration and the time left in whole milliseconds. Choose the currency and posting precision in the host.

```ts
import { prorateChange } from '@ever-co/proration';

const result = prorateChange({
  currency: 'EUR',
  decimals: 2,
  previous: '120',
  next: '300',
  periodMs: 31 * 86400000,
  remainingMs: 16 * 86400000,
});
// Credit 61.94 and charge 154.84. The net due is 92.90.
```

Time before the start counts as a full period. Time at or after the end counts as zero. Pass signed decimal strings for prices. Each posting rounds half up and is returned with six fractional digits. The share has twelve. The net is the exact difference between the two postings.

Handle `PRORATION_INVALID_INPUT` for invalid fields and `MONEY_AMOUNT_OVERFLOW` when a result exceeds the amount width. Calendar calculations, billing authority and payment stay in the host.
