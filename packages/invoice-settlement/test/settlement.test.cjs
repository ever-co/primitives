// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { confirmedInvoiceAmount, settleInvoice } = require('../dist/index.cjs');
const {
  balances,
  incoming,
  errors,
} = require('../../../spec/invoice-settlement/vectors/settlement.json');

test.each(balances)('$name', ({ input, expected }) => {
  const copy = structuredClone(input);
  expect(settleInvoice(input)).toStrictEqual(expected);
  expect(input).toStrictEqual(copy);
  copy.payments.reverse();
  expect(settleInvoice(copy)).toStrictEqual(expected);
});

test.each(incoming)('payment $name', ({ invoice, payment, expected }) => {
  expect(confirmedInvoiceAmount(invoice, payment)).toBe(expected);
});

test.each(errors)('refuse $name', ({ input, code }) => {
  expect(() => settleInvoice(input)).toThrow(expect.objectContaining({ code }));
});

const invalid = expect.objectContaining({ code: 'INVOICE_INVALID_INPUT' });
const invoice = balances[0].input;
test.each(Object.keys(invoice))('require own data for %s', (key) => {
  const forged = { ...invoice };
  delete forged[key];
  Object.setPrototypeOf(forged, invoice);
  expect(() => settleInvoice(forged)).toThrow(invalid);
  Object.defineProperty(forged, key, {
    get() {
      throw new Error('unexpected access');
    },
  });
  expect(() => settleInvoice(forged)).toThrow(invalid);
});

test('reject sparse lists and getters without calling them', () => {
  const payments = new Array(1);
  expect(() => settleInvoice({ ...invoice, payments })).toThrow(invalid);
  Object.defineProperty(payments, 0, {
    get() {
      throw new Error('unexpected access');
    },
  });
  expect(() => settleInvoice({ ...invoice, payments })).toThrow(invalid);
  const payment = Object.create({ amount: '1', currency: 'EUR' });
  expect(() => confirmedInvoiceAmount(invoice, payment)).toThrow(invalid);
});

test.each([undefined, null, false, 1, '1\n', ' 1', '1e0', '+1', '1.'])(
  'reject malformed payment %p',
  (amount) => {
    expect(() => confirmedInvoiceAmount(invoice, { amount, currency: 'JPY' })).toThrow(invalid);
  },
);

test('round the invoice once at each precision, without consulting a currency table', () => {
  for (let decimals = 0; decimals <= 12; decimals++) {
    const terms = { currency: 'EUR', currencyDecimals: decimals };
    const unit = decimals ? '0.' + '0'.repeat(decimals - 1) + '1' : '1';
    const payment = { amount: unit, currency: 'EUR' };
    expect(confirmedInvoiceAmount(terms, payment)).toBe(unit);
    if (decimals === 12) continue;
    const half = '0.' + '0'.repeat(decimals) + '5';
    expect(confirmedInvoiceAmount(terms, { ...payment, amount: half })).toBeNull();
    for (const sign of ['', '-']) {
      const row = { ...payment, amount: sign + unit };
      const result = settleInvoice({ ...terms, total: sign + half, payments: [row] });
      expect(result.roundedTotal).toBe(sign + unit);
      expect(result.state).toBe('SETTLED');
    }
  }
});
