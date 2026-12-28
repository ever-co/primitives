# Price resolution

One priced subject, one context, one answer: which candidate price row wins, what it resolves to, what
the "was" price was, whether the amount already contains tax, and why every other candidate did not
compete.

The behaviour is a port of the measured price engine of `ever-co/gauzy` at
`1019b07125ff7a0f28208f53fce3a7e08531023d`, read read-only at
`<root>/_research/ever-foundations-20261216/gauzy-pin/gauzy`. Every contract below cites the `path:line`
of that revision that it is stated from, measured in the pinned clone itself:

| Short   | Path inside the pinned clone                                                    |
| ------- | ------------------------------------------------------------------------------- |
| `PPS`   | `packages/plugins/pricing/src/lib/product-price/product-price.service.ts`       |
| `PPREF` | `packages/plugins/pricing/src/lib/price-preference/price-preference.service.ts` |
| `TYPES` | `packages/plugins/pricing/src/lib/pricing.types.ts`                             |

> **Anchor correction.** The line numbers in
> `workspace/projects/ever-primitives/research/pricing-plugin-2026-12/PRICING-INVENTORY.md` are offset by
> up to 29 lines from the same helpers in the pinned clone (`normalizeCurrency` is at `PPS:2143`, not
> `:2114`; `tierContains` at `PPS:1967`, not `:1964`; `assertTierIsFree` at `PPS:1634`, not `:1619`). The
> anchors here were re-measured against the clone; the inventory's _behaviour_ claims all held.

## Scope

**In:** eligibility filtering, resolution of what each candidate actually costs, elimination semantics,
the tie-break chain, the `originalAmount` rule, the tax-basis precedence, the margin guard as a report,
and the pure window/band/interval tests.

**Out:** reading anything from a store, currency conversion and rate lookup, tier-overlap as a
write-time constraint, margin enforcement on write, legacy catalog fallback, organization and tenant
scoping, and every human-readable sentence. Each is named by a contract below as something a host or a
module supplies.

## Vocabulary

Reused unchanged from the pinned contracts (`TYPES:23-116`), with no product type behind them:

```ts
PriceListType            SALE | OVERRIDE          // TYPES:23-34
PriceListStatus          DRAFT | ACTIVE | INACTIVE // TYPES:36-50
PriceStatus              DRAFT | ACTIVE | INACTIVE // TYPES:52-57
PriceComputeMode         AMOUNT | PERCENT_OFF      // TYPES:90-105
PriceBaseSource          LIST | COST | PRICE_LIST  // TYPES:107-116
PriceSource              PRICE_LIST | DEFAULT_PRICE // PPS:760 (VARIANT_RETAIL_PRICE is out of scope)
PricePreferenceAttribute CURRENCY | REGION | CHANNEL // TYPES:66-82, PPREF:99-130
```

`LIST` and `COST` name _where the host is asked_ for the base, not a table: `LIST` is the candidate's
external reference price (`PPS:1222-1250`, the legacy retail price in Gauzy) and `COST` the fallback cost
(`PPS:1874-1922`, the legacy unit cost in Gauzy). The primitive reads neither.

An **instant** is an ISO-8601 date-time with an explicit offset (`2026-06-15T12:00:00.000Z`,
`2026-06-15T14:00:00+02:00`). A local-time text without an offset is refused, because two runtimes would
read it as two instants. Windows compare up to nine fractional digits. Traces use UTC, retaining
significant digits beyond milliseconds. The public `instantMillis` helper returns whole milliseconds.

An **amount**, **band bound**, **share**, **cost** or **step** is `@ever-co/money`'s decimal text with at
most `Money.STORAGE_SCALE` (6) fractional digits.

## Input

```ts
interface PriceResolutionRequest {
  readonly currency: string; // C2
  readonly at: string; // C3, the clock is passed in
  readonly quantity?: string; // C4, default '1'
  readonly candidates: readonly PriceCandidate[]; // C6
  readonly lists: readonly PriceList[]; // the lists the candidates name
  readonly priceListId?: string; // C15/C16: the dry run of one list
  readonly channelId?: string; // C19
  readonly regionId?: string; // C19
  readonly channelCode?: string; // C42: the scope a preference may be keyed by
  readonly customerGroupIds?: readonly string[]; // C19
}

interface PriceCandidate {
  readonly id: string; // C7
  readonly currency: string; // C8
  readonly priceListId?: string | null; // C12/C13, absent = the default price
  readonly scope?: string | null; // C14
  readonly status?: PriceStatus; // C9, default ACTIVE (PPS:2266)
  readonly computeMode?: PriceComputeMode; // C21, default AMOUNT (PPS:2245)
  readonly amount?: string | null; // C21/C22
  readonly percent?: string | null; // C24
  readonly baseSource?: PriceBaseSource; // C23
  readonly basePriceListId?: string | null; // C30
  readonly roundTo?: string | null; // C28
  readonly costAmount?: string | null; // C29
  readonly minMarginPercent?: string | null; // C43/C44
  readonly compareAtAmount?: string | null; // display only, PPS:759
  readonly taxInclusive?: boolean | null; // C41
  readonly minQuantity?: string | null; // C11
  readonly maxQuantity?: string | null; // C11
  readonly startsAt?: string | null; // C10
  readonly endsAt?: string | null; // C10
}

interface PriceList {
  readonly id: string; // C7
  readonly type: PriceListType; // C35/C36/C37/C38
  readonly code?: string; // C48
  readonly status?: PriceListStatus; // C15, default ACTIVE
  readonly priority?: number; // C35/C37, integer, null = 0 (PPS:974-975)
  readonly currency?: string | null; // C18
  readonly channelId?: string | null; // C19
  readonly regionId?: string | null; // C19
  readonly customerGroupId?: string | null; // C19
  readonly startsAt?: string | null; // C17
  readonly endsAt?: string | null; // C17
  readonly taxInclusive?: boolean | null; // C41
  readonly scope?: string | null; // C14
}
```

## Ports the host supplies

All three are optional, synchronous and total: return `null` rather than throw, do the asynchronous
loading before the call, and never convert a currency inside them.

```ts
// C29: the bases the primitive is not allowed to read.
interface PriceBasePort {
  base(query: { candidate: PriceCandidate; source: PriceBaseSource.LIST | PriceBaseSource.COST }):
    { amount: string; currency: string } | null;
}

// C20: whether the candidate applies at all (Gauzy: rule rows with ownerType PRICE).
interface PriceRulesPort {
  applicability(candidate: PriceCandidate): { applies: boolean; matchedRules?: readonly string[] };
}

// C41/C42: one preference per scope key, or null when that scope states none.
interface PriceTaxPreferencePort {
  preference(attribute: PricePreferenceAttribute, value: string): boolean | null;
}

resolvePrice(request, ports?: { bases?: PriceBasePort; rules?: PriceRulesPort; taxPreferences?: PriceTaxPreferencePort })
```

## Result

```ts
type PriceResolutionResult = PriceResolution | PriceNoPrice;

interface PriceResolution {
  readonly kind: 'RESOLVED';
  readonly priceId: string; // C35-C38
  readonly currency: string;
  readonly amount: string; // C45, storage scale
  readonly source: PriceSource; // C46
  readonly priceListId: string | null; // null for a default price (C46)
  readonly baseAmount: string | null; // the base a derived winner derived from (PPS:1125)
  readonly computation: PriceComputation; // C27 echo (PPS:1149-1160)
  readonly originalAmount: string | null; // C40, null when it would not be a reduction
  readonly compareAtAmount: string | null; // C40, the caller's own figure, echoed at the storage scale
  readonly taxInclusive: boolean; // C41
  readonly matchedRules: readonly string[]; // C48
  readonly eliminated: readonly PriceElimination[]; // C47, every candidate that did not compete
  readonly notices: readonly PriceNotice[]; // C34, C44
}

interface PriceNoPrice {
  readonly kind: 'NO_PRICE';
  readonly currency: string;
  readonly eliminated: readonly PriceElimination[];
}

interface PriceElimination {
  readonly candidateId: string;
  readonly code: PriceEliminationCode;
}
interface PriceNotice {
  readonly candidateId: string;
  readonly code: PriceNoticeCode;
  readonly detail?: string;
}
```

`PriceEliminationCode` is `PRICE_ROW_CURRENCY_MISMATCH`, `PRICE_NOT_ACTIVE`, `PRICE_OUT_OF_WINDOW`,
`PRICE_QUANTITY_OUT_OF_TIER`, `PRICE_LIST_NOT_LOADED`, `PRICE_NOT_IN_REQUESTED_LIST`,
`PRICE_LIST_SCOPE_MISMATCH`, `PRICE_LIST_NOT_ACTIVE`, `PRICE_LIST_OUT_OF_WINDOW`,
`PRICE_LIST_CURRENCY_MISMATCH`, `PRICE_CHANNEL_MISMATCH`, `PRICE_REGION_MISMATCH`,
`PRICE_CUSTOMER_GROUP_MISMATCH`, `PRICE_RULES_REFUSED`, `PRICE_BASE_UNRESOLVED`, `PRICE_PERCENT_RANGE`.
`PriceNoticeCode` is `PRICE_COMPUTE_MODE_FIELDS`, `MARGIN_BELOW_MINIMUM`, `MARGIN_UNCHECKED`.

Hard refusals are thrown as `PriceResolverError` (a `@ever-co/errors` `DomainError`) with
`PRICE_INVALID_CURRENCY`, `PRICE_INVALID_DATE`, `PRICE_INVALID_DECIMAL`, `PRICE_REQUEST_INVALID`,
`PRICE_INVALID_PRIORITY`, `PRICE_CANDIDATE_ID_REQUIRED`, `PRICE_DUPLICATE_CANDIDATE`,
`PRICE_DUPLICATE_LIST`, `PRICE_PERCENT_REQUIRED`, `PRICE_BASE_SOURCE_REQUIRED`, `PRICE_ROUND_TO_INVALID`,
`PRICE_BASE_CURRENCY_MISMATCH`, `PRICE_BASE_CYCLE`, `PRICE_OVERRIDE_AMBIGUOUS`,
`PRICE_BELOW_MIN_MARGIN`. A refusal means the resolution has no answer, so none is returned.

## Contracts

Every rule the primitive implements, in the order it applies, with the pinned source it came from.
"eliminated" means recorded in `eliminated` and left out of the competition; "refused" means
`PriceResolverError`.

### Request

1. **The resolution reads only its arguments.** No ambient tenant, no request context, no clock, no
   store. Gauzy reads `RequestContext.currentTenantId()/currentOrganizationId()` in a `scope` getter
   (`PPS:575`, `PPREF:45-50`); the primitive receives scope as data (C14) and the clock as `at`.
2. **Currency codes are trimmed, upper-cased and must be three letters**, else
   `PRICE_INVALID_CURRENCY`. `PPS:2143-2151`.
3. **The instant is stated by the caller** and refused as `PRICE_INVALID_DATE` when it is not an instant
   or carries no offset. `PPS:2125-2141` (Gauzy defaults to now; a primitive does not read a clock).
4. **Quantity defaults to `1`** and is carried at the storage scale. `PPS:570`.
5. **Every amount, bound, share, cost and step the resolution reads is an exact decimal of at most 6
   fractional digits**; a wider one is refused with `PRICE_INVALID_DECIMAL`, never silently rounded. A
   value the resolution never needs — a price ending on a row that states a stored amount — is left to
   the caller, exactly as the pinned read path leaves it. `PPS:2160-2187`.
6. **One priced subject per call.** Gauzy buckets rows per variant and resolves each bucket alone
   (`PPS:593-608`); the primitive is the body of that loop, so the host calls it once per subject.
7. **Candidate and list identifiers are unique strings.** The resolved-amount map is keyed by candidate
   id (`PPS:995-1001`) and the last tie-break is that id (`PPS:985`), so a duplicate makes the winner
   depend on row order: `PRICE_CANDIDATE_ID_REQUIRED`, `PRICE_DUPLICATE_CANDIDATE`, `PRICE_DUPLICATE_LIST`.

### Eligibility

8. **A candidate is priced in the request's currency.** Gauzy filters it in the query
   (`PPS:583-591`); a primitive that is handed the rows states it: `PRICE_ROW_CURRENCY_MISMATCH`. No
   amount is ever converted.
9. **Only `ACTIVE` candidate rows compete.** `PPS:817-820`.
10. **Row windows are half-open `[startsAt, endsAt)`; a `null` bound is open.** A price that starts at an
    instant is in force at it; one that ends at an instant is not. `windowContains` `PPS:1985-1997`,
    applied at `PPS:822-829`.
11. **Quantity bands are closed `[minQuantity, maxQuantity]` with `null` bounds open**, compared as exact
    decimals and never by subtraction. `tierContains` `PPS:1967-1983`.
12. **A candidate whose `priceListId` names a list that was not loaded is not a default price**:
    eliminated `PRICE_LIST_NOT_LOADED`. Reading the absence as "no list" priced every row of a deleted
    list as the variant's default price (R2-27). `PPS:841-866`.
13. **A candidate with no list is the default price only when the request names no list.**
    `PPS:845-852`.
14. **A list of a different scope has no say over the row.** Gauzy compares `tenantId` and
    `organizationId` of the row and its list; the primitive compares the scope string each carries, and
    only when both carry one: `PRICE_LIST_SCOPE_MISMATCH`. `PPS:868-877`.
15. **Only an `ACTIVE` list competes — except in the dry run of that very list**, where `DRAFT` and
    `INACTIVE` are eligible because asking about a list being built is the point of a dry run.
    `PPS:879-884`.
16. **When the request names a list, only that list's rows compete**, including the default rows of the
    same variant, which are eliminated `PRICE_NOT_IN_REQUESTED_LIST`. `PPS:886-891`, `PPS:849-852`.
17. **List windows are half-open like row windows**: `PRICE_LIST_OUT_OF_WINDOW`. `PPS:893-896`.
18. **A list that states a currency must match the candidate's.** `PPS:898-901`.
19. **A list bound to a channel, a region or a customer group applies only inside it**:
    `PRICE_CHANNEL_MISMATCH`, `PRICE_REGION_MISMATCH`, `PRICE_CUSTOMER_GROUP_MISMATCH`. `PPS:903-915`.
20. **The rules port may withdraw a candidate** (`PRICE_RULES_REFUSED`). Gauzy's open-scope rows
    (`variantId` null, `PPS:1646-1652`) get their applicability from platform rule rows with
    `ownerType = PRICE`, which the pricing plugin does not own; the only cross-package contract there is
    the `rules` primitive (`RuleOwnerType.PRICE`). There is no pinned line inside the plugin to cite: the
    read happens outside it, so the primitive exposes it as a port rather than inventing a rule.

### What each candidate costs

21. **An `AMOUNT` candidate competes on the amount it states**, at the storage scale. `PPS:1075-1090`.
22. **A candidate that states neither an amount nor a derivation is eliminated**
    `PRICE_BASE_UNRESOLVED`. `PPS:1076-1081`.
23. **A `PERCENT_OFF` candidate must state a share and a base source**: `PRICE_PERCENT_REQUIRED`
    (`PPS:1500-1506`), `PRICE_BASE_SOURCE_REQUIRED` (`PPS:1527-1530`). A derived price with no share would
    be answered with the base — the second answer contract 34 refuses.
24. **The share is a signed fraction with `-1000 < percent <= 1`** (`0.25` is 25 % off, `-0.15` a 15 %
    markup). Outside it the candidate is eliminated `PRICE_PERCENT_RANGE`. Read-time ceiling
    `PPS:1108-1116`; write-time bounds `PPS:1514-1524`, which the resolver enforces too because it has no
    write path and a stored share outside the range is data the caller must fix.
25. **A derived amount that comes out negative is eliminated** `PRICE_PERCENT_RANGE`: charging it would
    be a refund, and a step or the storage boundary can round it to a free product. `PPS:1114-1121`.
26. **A candidate whose base cannot be resolved is eliminated** `PRICE_BASE_UNRESOLVED` and is never
    compared on a guessed number. `PPS:1093-1101`.
27. **Derivation is `base − base × share`, then the step, then the scale**: `base.multiply(share)` and
    `base.subtract(...)` — never `base × (1 − share)` — then `roundToIncrement(roundTo)` when a step is
    stated, else `round(HALF_UP, Money.STORAGE_SCALE)`. The price ending is applied _before_ the currency
    boundary, which belongs to the caller. `PPS:1180-1199`.
28. **A price ending that is not a positive decimal refuses the resolution**: `PRICE_ROUND_TO_INVALID`
    for zero or a negative, `PRICE_INVALID_DECIMAL` for text that is not a decimal. `PPS:1469-1472`.
29. **`LIST` and `COST` bases come from the base port.** The row's own `costAmount` wins over the port.
    A port amount stated in another currency refuses `PRICE_BASE_CURRENCY_MISMATCH` — the failure is
    closed, never a silent conversion (`PPS:1222-1250`, `PPS:1253-1258`); a port amount that is not
    positive is no cost at all (`PPS:1874-1892`).
30. **A `PRICE_LIST` base is what that list's own winner resolves to** for the same candidates: the base
    list's rows are filtered from the same candidate set and run the same algorithm.
    `resolveListAmount` `PPS:1304-1348`.
31. **A chain of derived lists is followed at most 5 lists deep** (`MAX_BASE_LIST_DEPTH = 5`,
    `PPS:75`); a derivation asked at depth 5 has no base and is eliminated `PRICE_BASE_UNRESOLVED`
    (`PPS:1263-1266`). Depth counts the derivation being asked, starting at 0 for the candidate the
    caller named.
32. **A chain that returns to a list it already read refuses** `PRICE_BASE_CYCLE`: no amount in it is
    ever computed. `PPS:1267-1271`, write-time `PPS:1580-1585` and `PPS:1541-1545`.
33. **Eliminations found inside a base-list resolution are not reported upward.** Gauzy builds a local
    notice array per nested pass and drops it (`PPS:1330-1336`); the primitive keeps that, so `eliminated`
    names the candidates of the subject the caller asked about and never the internals of a base list.
34. **A candidate that states a stored amount _and_ a derivation competes on its stored amount** and
    carries the notice `PRICE_COMPUTE_MODE_FIELDS`, because the pair is mutually exclusive by contract and
    the row that breaks it is a defect the caller must see. Read-time behaviour `PPS:1075-1090`, rule
    `PPS:1483-1489`.

### Winning

35. **The tie-break is a total order**: a list-bearing candidate before a default one; an `OVERRIDE` list
    before another list; the higher `priority` first (`null` is 0); the **lower resolved amount** first;
    then compare identifiers using English collation. When distinct identifiers collate equally, compare
    their UTF-16 code units in ascending order. This fixes the locale for every host and gives distinct
    identifiers a total order even when their Unicode spellings are equivalent. `PPS:954-986`.
36. **An eligible `OVERRIDE` list wins outright**, whatever the default price is. `PPS:905-909`.
37. **Two `OVERRIDE` lists at the same priority refuse** `PRICE_OVERRIDE_AMBIGUOUS`: choosing one silently
    makes a negotiated price depend on row order. Two rows of the _same_ override list are not a rival
    pair and fall to contract 35. `PPS:910-923`.
38. **A `SALE` and the default price tie → the `SALE` wins**; a `SALE` above the default price loses to
    it. `PPS:937-947`.
39. **A candidate competes on its resolved amount**, never on a stored number it did not compute.
    `amountOf` `PPS:995-1001`.
40. **`originalAmount` is the lowest resolved amount among the candidates of a non-`SALE` list, else the
    first surviving default candidate's resolved amount in input order. Suppress it when it is no higher
    than the amount charged.** See RF08 for multiple defaults. `PPS:1010-1033`.

### Tax and margin

41. **Tax basis precedence: candidate row, then its list, then the preference port, then `false`.**
    `PPS:737-744`.
42. **The preference port is asked about the keys the request states, in the fixed order currency →
    region → channel**, and stops at the first answer. `PPREF:99-130`.
43. **The margin floor is `cost / (1 − minMarginPercent)`** and refuses `PRICE_BELOW_MIN_MARGIN` when the
    divisor is zero or negative. Keep the floor at the twelve-place working scale when comparing a
    six-place price. Rounding the floor to storage scale first can hide a shortfall.
    `minimumPriceForMargin` `PPS:1794-1809`.
44. **At resolution time the margin guard reports and never refuses**: `MARGIN_BELOW_MINIMUM` when the
    resolved amount is below the floor, `MARGIN_UNCHECKED` when the floor could not be computed.
    `marginNotice` `PPS:1828-1860`.

### The answer

45. **Every amount the resolution returns is at the storage scale** (6 fractional digits) and never wider;
    when a step was given it is a whole multiple of that step. The currency's own scale is the caller's
    boundary, not this one's. `PPS:1188-1193`, `PPS:2175-2187`.
46. **`source` is `PRICE_LIST` for a candidate of a list and `DEFAULT_PRICE` for a default candidate.**
    `PPS:760`. `VARIANT_RETAIL_PRICE` (`TYPES:86`, `PPS:781-810`) is the legacy catalog fallback and is
    out of this primitive.
47. **When no candidate survives the result is `NO_PRICE` with every elimination recorded.** Gauzy then
    reads the legacy `product_variant_price` row (`PPS:660-668`, `PPS:686-700`); the primitive states that
    nothing competed and lets the host decide what, if anything, to fall back to.
48. **`matchedRules` names the conditions that narrowed the candidate set**, rules first, then the list,
    its bindings, the band, the windows, the tax basis and the context. `traceOf` `PPS:2015-2046`.

## Pure window and band tests

The interval primitives are exported because they are the part every pricing module re-implements, and
because a write-time tier guard is built from them. An empty or reversed window overlaps nothing.
A reversed band contains no quantities. Equal band bounds contain that one quantity.

| Function                                                   | Contract                                                       | Anchor          |
| ---------------------------------------------------------- | -------------------------------------------------------------- | --------------- |
| `windowContains(startsAt, endsAt, at)`                     | C10                                                            | `PPS:1985-1997` |
| `periodsOverlap(leftStart, leftEnd, rightStart, rightEnd)` | half-open windows share an instant                             | `PPS:1678-1699` |
| `tierOverlaps(leftMin, leftMax, rightMin, rightMax)`       | `leftMin ≤ rightMax AND rightMin ≤ leftMax`, `null` bound open | `PPS:1748-1767` |
| `tierContains(quantity, minQuantity, maxQuantity)`         | C11                                                            | `PPS:1967-1983` |
| `minimumPriceForMargin(cost, minMarginPercent, currency)`  | C43                                                            | `PPS:1794-1809` |

## Vectors and how to replay them

`spec/price-resolver/vectors/` holds the behaviour as data. Any implementation of the contracts above can
be tested against it without this package.

| File               | Rule                                                                                             | Vectors |
| ------------------ | ------------------------------------------------------------------------------------------------ | ------- |
| `functions.json`   | C3, C5, C10, C11, C17, C43 (the interval tests and the margin floor, each at its edge)           | 47      |
| `edges.json`       | C10, C11, C17, C35 (precise windows, empty intervals, tied identifiers)                          | 14      |
| `eligibility.json` | C8, C9, C12, C13, C14, C15, C16, C18, C19, C20, C48                                              | 26      |
| `windows.json`     | C3, C10, C17 (row and list window edges, `null` bounds both sides)                               | 12      |
| `bands.json`       | C4, C5, C11 (band edges, `null` bounds, overlapping bands, quantity scale)                       | 14      |
| `percent.json`     | C5, C23, C24, C25, C27 (share at `1`, just above `1`, `-1000`, just below; negative derivations) | 15      |
| `rounding.json`    | C5, C21, C27, C28, C34, C45 (zero, negative and non-decimal endings, step quantisation)          | 15      |
| `chains.json`      | C16, C26, C30, C31, C32, C33 (five deep, six deep, two-row cycle, self-cycle)                    | 8       |
| `bases.json`       | C22, C26, C29 (a port that refuses, currency mismatch, the cost rules)                           | 12      |
| `precedence.json`  | C35, C36, C37, C38, C39 (a case per step of the tie-break, the two overrides, the sale tie)      | 18      |
| `references.json`  | C40 (`originalAmount`, including its suppression)                                                | 12      |
| `tax.json`         | C41, C42 (row, list, currency, region, channel, none)                                            | 18      |
| `margin.json`      | C34, C43, C44 (below the floor, at it, uncomputable, notice order)                               | 15      |
| `validation.json`  | C2, C3, C5, C7, C47                                                                              | 22      |
|                    |                                                                                                  | **248** |

A row is one of:

```jsonc
{ "id": "W03", "rule": "C10", "anchor": "PPS:1985-1997",
  "input": { "request": { … }, "bases": { "R1": { "amount": "10", "currency": "USD" } },
             "taxPreferences": [ … ], "rules": { "R1": { "applies": false } } },
  "expect": { "kind": "RESOLVED", "priceId": "R1", "amount": "10.000000" } }
```

or, for a hard refusal, `"expect": { "throws": "PRICE_ROUND_TO_INVALID" }`, or for the pure functions,
`"input": { "call": "tierOverlaps", "args": [ … ] }, "expect": { "result": true }`.

**Replay contract.** `expect` names the fields that must match **exactly**; a field it does not name is
not asserted. `eliminated` and `notices`, when named, are asserted as whole arrays in the order the
primitive reports them: eligibility eliminations in candidate input order, then resolution eliminations in
candidate input order (contract 33 keeps nested passes out). A notice is matched by the candidate it names
and its code; its `detail` is prose for an operator and no vector depends on wording. A `bases`,
`taxPreferences` or `rules` block in `input` is turned into the matching port by the replay harness; the
primitive itself never reads these blocks. Amounts, bounds and shares in a vector are written as decimal
text, never as JSON numbers.

Every expected value was derived from the pinned source at the cited `path:line` and from this
document — never by running the implementation that the vectors test.

## What a host must add on top

The primitive answers one question about candidates it was handed. A module that prices a real catalogue
still has to: load the candidate rows and their lists for one subject and one currency; supply the three
ports; scope the read to the caller's tenant and organization; enforce write-time guards (tier overlap
against stored rows, the margin floor, the amount-XOR-derivation shape, the base-chain check before a
write, live-list checks); convert between currencies with a rate table; decide the legacy fallback; apply
the currency's own rounding boundary to `amount`; and turn `matchedRules`/`notices` into the sentence an
operator reads.
