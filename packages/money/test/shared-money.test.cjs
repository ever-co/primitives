// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { Money, RoundingMode } = require('../dist/index.cjs');
const cases = require('../../../spec/money/vectors/money.json');

test.each(cases)('$label', ({ op, amount, currency, mode, scale, weights, divisor, expected, error }) => {
  const value = Money.of(amount, currency);
  switch (op) {
    case 'round':
      expect(RoundingMode[mode]).toBeDefined();
      expect(value.round(RoundingMode[mode]).amount).toBe(expected);
      break;
    case 'divide': {
      const divide = () => value.divide(divisor, { scale, mode: RoundingMode[mode ?? 'HALF_UP'] });
      if (error) expect(divide).toThrow(expect.objectContaining({ code: error }));
      else expect(divide().amount).toBe(expected);
      break;
    }
    case 'allocate':
      expect(value.allocate(weights).map(part => part.amount)).toEqual(expected);
      break;
    default:
      throw new Error('Unsupported operation ' + op);
  }
});
