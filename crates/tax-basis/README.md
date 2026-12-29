# ever-tax-basis

Assess an ordered chain of resolved tax parts on a rounded net value. Use decimal strings for monetary inputs, rates, quantities and allocation factors. Provide parts in posting order and exclude non-posting entries.

```rust
use ever_tax_basis::{assess_tax_parts, Charge, TaxLineInput, TaxPart};

let result = assess_tax_parts(&TaxLineInput {
    currency: "USD".into(),
    decimals: 2,
    net: "9.90".into(),
    quantity: "1".into(),
    parts: vec![TaxPart {
        charge: Charge::Percent { rate: "0.05".into() },
        is_compound: false,
        base_factor: "1".into(),
        factor_percent: "100".into(),
    }],
})?;
assert_eq!(result.tax_amount, "0.500000");
# Ok::<(), ever_tax_basis::TaxError>(())
```

## Balancing document tax

Supply a rounded document total and exact shares in minor units. Each optional `room` limits the adjustment to that line after truncation. Check for an unassigned amount before posting.

```rust
use ever_tax_basis::{balance_tax_shares, TaxUnitShare};

let balance = balance_tax_shares("2", &[
    TaxUnitShare { numerator: "9".into(), denominator: "10".into(), room: Some("0".into()) },
    TaxUnitShare { numerator: "4".into(), denominator: "5".into(), room: Some("1".into()) },
])?;
assert_eq!(balance.parts, ["0", "1"]);
assert_eq!(balance.unassigned, "1");
# Ok::<(), ever_tax_basis::TaxError>(())
```

The [shared specification](../../spec/tax-basis/README.md) defines rounding and error codes. Decode external records with Serde before assessment. Treat decoding failures as `TaxError::InvalidInput`.
