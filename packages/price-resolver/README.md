# @ever-co/price-resolver

Decides which price applies to one subject in one context: eligibility, derivation, the tie-break, and
the reason every candidate that did not compete was dropped. It prices nothing of its own — the amount
arithmetic is `@ever-co/money`'s — and it reads nothing of its own: no clock, no tenant, no rate table,
no catalogue.

The behaviour is specified in [`spec/price-resolver`](../../spec/price-resolver/README.md) with the
pinned product line each contract came from, and replayed from the shared vectors in
[`spec/price-resolver/vectors`](../../spec/price-resolver/vectors).

## Use

```ts
import { resolvePrice } from '@ever-co/price-resolver';

const resolution = resolvePrice(
  {
    currency: 'USD',
    at: '2026-06-15T12:00:00.000Z',
    quantity: '12',
    lists: [{ id: 'L1', code: 'JUNE', type: 'SALE' }],
    candidates: [
      { id: 'r1', currency: 'USD', amount: '12.00', minQuantity: '1', maxQuantity: '10' },
      { id: 'r2', currency: 'USD', amount: '10.00', minQuantity: '11', maxQuantity: null },
      { id: 'r3', currency: 'USD', amount: '11.00' },
    ],
  },
  {
    bases: {
      base: ({ candidate, source }) => (source === 'LIST' ? { amount: '10.00', currency: 'USD' } : null),
    },
  },
);

resolution.kind; // 'RESOLVED'
resolution.priceId; // 'r2'
resolution.amount; // '10.000000'
resolution.originalAmount; // '11.000000' — the default price it beats
resolution.eliminated; // [{ candidateId: 'r1', code: 'PRICE_QUANTITY_OUT_OF_TIER' }]
```

One call is one subject in one currency at one instant. A catalogue of thirty variants is thirty calls;
the primitive never buckets rows for you, because the bucketing is where a host's data model shows.

## What the host supplies

| Port                        | Why the primitive cannot answer it                                         |
| --------------------------- | -------------------------------------------------------------------------- |
| `bases.base`                | the subject's list price and unit cost, which live in the host's catalogue |
| `rules.applicability`       | whether the row applies, which lives in the host's rule set                |
| `taxPreferences.preference` | the tax convention of a currency, region or channel                        |

A port is total: `null` means "the host has nothing", and the candidate is eliminated with a reason
rather than priced on a guess. A port that throws about a currency it cannot serve is refused closed
(`PRICE_BASE_CURRENCY_MISMATCH`), never converted.

## Reading the answer

`RESOLVED` carries the winner's `amount` at the storage scale, the `computation` that produced it, the
`originalAmount` a storefront may strike through, the tax basis, `matchedRules` naming what applied, and
`notices` for the rows that competed but are defective. `NO_PRICE` carries every `eliminated` reason and
nothing else: the fallback a host reaches for then (a legacy catalogue price, an out-of-stock message)
is the host's decision, not this one's.

A request that is not usable price data, two override lists at one priority, and a chain of derived
price lists that returns to a list it already read are refused as `PriceResolverError`, so a caller never
sees a silently guessed winner.
