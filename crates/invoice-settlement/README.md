# ever-invoice-settlement

Calculate invoice balances from signed postings in decimal text. Supply the precision that applied when the invoice was issued. Entries in other currencies are excluded. Refunds reduce the net paid.

```rust
use ever_invoice_settlement::{InvoiceInput, InvoicePosting, InvoiceState, settle_invoice};

let invoice = InvoiceInput {
    currency: "EUR".into(),
    currency_decimals: 2,
    total: "9.995".into(),
    payments: vec![InvoicePosting { currency: "EUR".into(), amount: "12".into() }],
};
let balance = settle_invoice(&invoice)?;
assert_eq!(balance.state, InvoiceState::Overpaid);
assert_eq!(balance.amount_due, "0");
assert_eq!(balance.credit, "2");
# Ok::<(), ever_invoice_settlement::InvoiceError>(())
```

The total rounds once with ties away from zero. Each payment retains full precision. Supply each entry once and check authorization in the host. `confirmed_invoice_amount` accepts only positive, exact payments in the invoice currency. It returns `Ok(None)` for a currency or precision mismatch or a nonpositive payment. Invalid fields and overflowing balances return errors.
