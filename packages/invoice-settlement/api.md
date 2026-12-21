# API report

## dist/index.d.cts

```ts
export interface InvoiceCurrency {
  readonly currency: string;
  readonly currencyDecimals: number;
}
export interface InvoicePosting {
  readonly currency: string;
  readonly amount: string;
}
export interface InvoiceInput extends InvoiceCurrency {
  readonly total: string;
  readonly payments: readonly InvoicePosting[];
}
export interface InvoiceBalance {
  readonly currency: string;
  readonly roundedTotal: string;
  readonly netPaid: string;
  readonly amountDue: string;
  readonly credit: string;
  readonly state: 'OPEN' | 'SETTLED' | 'OVERPAID';
}
/** Check a positive, exact payment in the invoice currency. Authorization belongs to the caller. */
export declare function confirmedInvoiceAmount(invoice: InvoiceCurrency, payment: InvoicePosting): string | null;
/** Settle a complete ledger snapshot. Supply refunds as negative entries. */
export declare function settleInvoice(input: InvoiceInput): InvoiceBalance;
```

## dist/index.d.ts

```ts
export interface InvoiceCurrency {
  readonly currency: string;
  readonly currencyDecimals: number;
}
export interface InvoicePosting {
  readonly currency: string;
  readonly amount: string;
}
export interface InvoiceInput extends InvoiceCurrency {
  readonly total: string;
  readonly payments: readonly InvoicePosting[];
}
export interface InvoiceBalance {
  readonly currency: string;
  readonly roundedTotal: string;
  readonly netPaid: string;
  readonly amountDue: string;
  readonly credit: string;
  readonly state: 'OPEN' | 'SETTLED' | 'OVERPAID';
}
/** Check a positive, exact payment in the invoice currency. Authorization belongs to the caller. */
export declare function confirmedInvoiceAmount(invoice: InvoiceCurrency, payment: InvoicePosting): string | null;
/** Settle a complete ledger snapshot. Supply refunds as negative entries. */
export declare function settleInvoice(input: InvoiceInput): InvoiceBalance;
```
