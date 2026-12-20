// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { assessTaxParts, calculationBasisOf } = require('../dist/index.cjs');
const vectors = require('../../../spec/tax-basis/vectors/parts.json');

function fails(action, code) {
  expect(action).toThrow(expect.objectContaining({ code }));
}

test.each(vectors.basis)('select basis %#', ({ amountType, isCompound, expected }) => {
  expect(calculationBasisOf(amountType, isCompound)).toBe(expected);
});
test.each(vectors.cases)('$name', ({ input, expected }) => {
  const copy = structuredClone(input);
  const result = assessTaxParts(copy);
  expect(result).toStrictEqual(expected);
  expect(copy).toStrictEqual(input);
  expect(assessTaxParts(copy)).toStrictEqual(result);
});
test.each(vectors.errors)('reject $name', ({ input, code }) => {
  fails(() => assessTaxParts(input), code);
});

test('reject invalid flags even when the other flag selects a basis', () => {
  fails(() => calculationBasisOf('FIXED', 0), 'TAX_INVALID_INPUT');
  fails(() => calculationBasisOf('fixed', true), 'TAX_INVALID_INPUT');
  expect(calculationBasisOf(undefined, true)).toBe('RUNNING_TOTAL');
});

test('reject missing, inherited and computed data without evaluating a getter', () => {
  const input = { currency: 'USD', decimals: 2, net: '1', quantity: '1', parts: [] };
  const getter = jest.fn(() => '1');
  const hole = Array(1);
  const indirect = Object.defineProperty([], 0, { enumerable: true, get: getter });
  for (const bad of [null, Object.create(input), { ...input, parts: hole }, { ...input, parts: indirect },
    Object.defineProperty({ ...input }, 'net', { get: getter })]) {
    fails(() => assessTaxParts(bad), 'TAX_INVALID_INPUT');
  }
  expect(getter).not.toHaveBeenCalled();
});

test('round compound charges against an independent integer reference', () => {
  const part = { amountType: 'PERCENT', rate: '0.125', baseFactor: '1', factorPercent: '100', isCompound: true };
  for (let cents = 1; cents <= 64; cents++) {
    let running = cents;
    const expected = [];
    for (let n = 0; n < 4; n++) {
      const amount = Math.floor((running + 4) / 8);
      expected.push({ basis: 'RUNNING_TOTAL', baseAmount: (running / 100).toFixed(6), amount: (amount / 100).toFixed(6) });
      running += amount;
    }
    const input = { net: (cents / 100).toFixed(2), quantity: '1', decimals: 2, currency: 'USD', parts: Array(4).fill(part) };
    expect(assessTaxParts(input)).toStrictEqual({ parts: expected, taxAmount: ((running - cents) / 100).toFixed(6) });
  }
});
