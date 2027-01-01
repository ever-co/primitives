# Pick line outcomes

Decide the fields to record on one line. The caller supplies an authorized snapshot and owns bin checks, ledger availability, movements, transactions, counters, pricing and events.

## Inputs

Use a line `status` from [pick waves](../pick-wave/README.md), a positive `requested` quantity and one `action`.

| Action | Other required data |
| --- | --- |
| `pick` | `amount` of the requested item taken |
| `substitute` | `amount` of a replacement taken and a boolean `hasVariant` indicating that a replacement was named |
| `skip` | None |

Use normalized decimal strings. The whole part is zero or one to fourteen ASCII digits without a leading zero. A period and exactly six fractional digits follow. A negative amount begins with a minus. Zero is always `0.000000`. The caller normalizes raw quantities before asking for a decision. This function performs no rounding.

Validate required fields before applying the rules. Ignore unrelated fields. Malformed input raises `PICK_LINE_INVALID_INPUT` in TypeScript. Rust rejects malformed requests on decoding. Use a typed request for a business refusal.

## Decisions in order

1. For a pick, refuse a negative amount with `PICK_NEGATIVE_QUANTITY` or an amount above the request with `PICK_OVER_QUANTITY`. These checks precede the line status check.
2. Only a PENDING line accepts an outcome. Otherwise return `PICK_LINE_HAS_OUTCOME`.
3. For a substitution, refuse a missing variant or a nonpositive amount with `PICK_INVALID_SUBSTITUTION`. Refuse an amount above the request with `PICK_OVER_QUANTITY`.

A refusal gives a `reason` and no write fields. Otherwise use only the returned fields as a proposed update.

| Operation | `next` | Quantities |
| --- | --- | --- |
| Exact pick | PICKED | `picked` equals requested, `short` equals zero |
| Smaller pick, including zero | SHORT | `picked` equals amount, `short` equals requested minus amount |
| Skip | SKIPPED | `short` equals requested |
| Substitution | PICKED | `substitute` equals amount, even for a partial replacement |

A missing quantity field means leave it unchanged. A substitution measures a different item. Its PICKED label records the line outcome. The caller must determine any remaining order obligation independently.
