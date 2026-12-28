// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { receiptValue } = require('../dist/index.cjs');
const cases = require('../../../spec/receipt-value/vectors/receipts.json');

test.each(cases)('$name', ({ input, expected, code }) => {
  Object.freeze(input);
  if (code) {
    expect(() => receiptValue(input)).toThrow(expect.objectContaining({ code }));
  } else {
    expect(receiptValue(input)).toBe(expected);
  }
});

const sample = cases[0].input;
const invalid = (input) => {
  expect(() => receiptValue(input)).toThrow(
    expect.objectContaining({ code: 'RECEIPT_VALUE_INVALID_INPUT' }),
  );
};

test('reads only own data fields', () => {
  for (const key of Object.keys(sample)) {
    const input = { ...sample };
    delete input[key];
    invalid(Object.assign(Object.create({ [key]: sample[key] }), input));
    const get = jest.fn(() => sample[key]);
    invalid(Object.defineProperty(input, key, { get }));
    expect(get).not.toHaveBeenCalled();
  }
  expect(receiptValue(Object.assign(Object.create(null), sample))).toBe('0.33');
});

test('rejects malformed inputs', () => {
  for (const input of [null, undefined, '1', 0, true, Object.assign([], sample)]) invalid(input);
  for (const decimals of [NaN, Infinity, 2n, false]) invalid({ ...sample, decimals });
  invalid({ ...sample, quantity: '0'.repeat(50000) });
});

test('every split gives the same total at every cumulative boundary', () => {
  for (let quantity = 1; quantity <= 14; quantity++) {
    for (let value = 0; value <= 17; value++) {
      const share = (before, size) =>
        Number(
          receiptValue({
            value: String(value),
            quantity: String(quantity),
            decimals: 0,
            receivedBefore: String(before),
            received: String(size),
          }),
        );
      let sum = 0;
      for (let end = 1; end <= quantity; end++) {
        sum += share(end - 1, 1);
        const product = value * end;
        const expected = Math.floor(product / quantity) + Number((product % quantity) * 2 >= quantity);
        expect(sum).toBe(expected);
        expect(share(0, end)).toBe(sum);
      }
      expect(sum).toBe(value);
    }
  }
});
