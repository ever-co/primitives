# @ever-co/invoice-settlement

Use decimal strings to settle one invoice in its original currency. Supply the precision that applied when the invoice was issued.

```ts
import { settleInvoice, confirmedInvoiceAmount } from '@ever-co/invoice-settlement';

const terms = { currency: 'EUR', currencyDecimals: 2 };
const payment = { amount: '10.50', currency: 'EUR' };
confirmedInvoiceAmount(terms, payment); // '10.5'
const balance = settleInvoice({
  ...terms,
  total: '10.495',
  payments: [payment, { amount: '-1', currency: 'EUR' }],
});
// balance.state === 'OPEN', balance.amountDue === '1'
```

Record refunds with a minus sign. Supply each posted entry exactly once. An overpayment leaves zero due and a positive credit. Other currencies are excluded. Missing or malformed amounts are errors. Convert legacy values to validated decimal strings before use.

`confirmedInvoiceAmount` checks only the numeric terms. It returns null for a different currency, a nonpositive amount or a fraction of a minor unit. Check the connector, event identity, live mode, invoice access and final status in the host before booking a payment.
