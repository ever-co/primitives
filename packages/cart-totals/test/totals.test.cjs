// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { calculateCartTotals, assertCartTotals } = require('../dist/index.cjs');
const { cases, errors, mismatches } = require('../../../spec/cart-totals/vectors/totals.json');

const invalid = expect.objectContaining({ code: 'TOTALS_INVALID_INPUT' });
const empty = cases[0].input;

test.each(cases)('$name', ({ input, expected }) => {
  const original = structuredClone(input);
  const totals = calculateCartTotals(input);
  expect(totals).toStrictEqual(expected);
  expect(assertCartTotals(totals)).toBeUndefined();
  expect(input).toStrictEqual(original);
  for (const value of Object.values(original)) if (Array.isArray(value)) value.reverse();
  expect(calculateCartTotals(original)).toStrictEqual(expected);
});

test.each(errors)('refuse $name', ({ input, code }) => {
  expect(() => calculateCartTotals(input)).toThrow(expect.objectContaining({ code }));
});

test.each(mismatches)('detect $name', ({ snapshot, code }) => {
  expect(() => assertCartTotals(snapshot)).toThrow(expect.objectContaining({ code }));
});

test.each(Object.keys(empty))('require own data for %s', (key) => {
  const value = { ...empty };
  delete value[key];
  expect(() => calculateCartTotals(value)).toThrow(invalid);
  Object.setPrototypeOf(value, empty);
  expect(() => calculateCartTotals(value)).toThrow(invalid);
  Object.defineProperty(value, key, {
    get: () => {
      throw Error('unexpected getter');
    },
  });
  expect(() => calculateCartTotals(value)).toThrow(invalid);
});

test.each(['creditLines', 'transactions', 'documentAdjustments'])('check optional list %s', (key) => {
  for (const value of [null, undefined, Array(1), [[]], 1, '']) {
    expect(() => calculateCartTotals({ ...empty, [key]: value })).toThrow(invalid);
  }
  expect(calculateCartTotals(Object.assign(Object.create({ [key]: [] }), empty))).toEqual(
    cases[0].expected,
  );
});

test('reject accessors and numeric amounts without extra coercions', () => {
  const line = cases[1].input.lines[0];
  const fail = jest.fn(() => '1');
  for (const unitPrice of [1, NaN, 1n, { toString: fail }, null]) {
    expect(() => calculateCartTotals({ ...empty, lines: [{ ...line, unitPrice }] })).toThrow(invalid);
  }
  const lines = Object.defineProperty([], 0, { get: fail });
  expect(() => calculateCartTotals({ ...empty, lines })).toThrow(invalid);
  expect(() => calculateCartTotals({ ...empty, lines: [{ ...line, isTaxInclusive: 1 }] })).toThrow(
    invalid,
  );
  const snapshot = Object.defineProperty({ ...cases[0].expected }, 'taxTotal', { get: fail });
  expect(() => assertCartTotals(snapshot)).toThrow(invalid);
  expect(fail).not.toHaveBeenCalled();
});

test('carry all owner amounts until the posting boundary', () => {
  const input = {
    ...empty,
    lineTaxLines: ['99999999999999', '1', '-1'].map((amount) => ({ amount, ownerId: 'item' })),
  };
  expect(calculateCartTotals(input).grandTotal).toBe('99999999999999.000000');
});

test('compare exact line rounding and balances with integer arithmetic at every precision', () => {
  for (let precision = 0; precision <= 6; precision++) {
    for (let n = -55; n <= 55; n++) {
      const rate = 10n ** BigInt(6 - precision);
      const raw = BigInt(n) * 125000n;
      const rounded = ((BigInt(Math.abs(n)) * 125000n + rate / 2n) / rate) * rate;
      const signed = raw < 0n ? -rounded : rounded;
      const result = calculateCartTotals({
        ...empty,
        currencyDecimals: precision,
        lines: [{ id: 'item', isTaxInclusive: false, quantity: String(n), unitPrice: '0.125' }],
        creditLines: ['1'],
      });
      const micro = (key) => BigInt(result[key].replace('.', ''));
      expect(micro('grandTotal')).toBe(signed);
      expect(micro('outstandingTotal')).toBe(signed - 1000000n);
    }
  }
});
