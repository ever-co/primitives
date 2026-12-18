// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { Money, RoundingMode } = require('../dist/index.cjs');
const cases = require('../../../spec/money/vectors/money.json');

test.each(cases)(
  '$label',
  ({ op, amount, currency, mode, scale, weights, divisor, increment, expected, error }) => {
    const value = Money.of(amount, currency);

    switch (op) {
      case 'round':
        expect(RoundingMode[mode]).toBeDefined();
        expect(value.round(RoundingMode[mode]).amount).toBe(expected);
        break;
      case 'divide': {
        const divide = () =>
          value.divide(divisor, { scale, mode: RoundingMode[mode ?? 'HALF_UP'] });
        if (error) expect(divide).toThrow(expect.objectContaining({ code: error }));
        else expect(divide().amount).toBe(expected);
        break;
      }
      case 'allocate':
        expect(value.allocate(weights).map((part) => part.amount)).toEqual(expected);
        break;
      case 'roundToIncrement': {
        expect(RoundingMode[mode]).toBeDefined();
        const quantise = () => value.roundToIncrement(increment, RoundingMode[mode]);

        if (error) {
          expect(quantise).toThrow(expect.objectContaining({ code: error }));
          break;
        }

        const { rounded, difference } = quantise();

        expect(rounded.amount).toBe(expected.rounded);
        expect(difference.amount).toBe(expected.difference);
        // The correction the caller records has to bring the original amount to the rounded one.
        expect(value.add(difference).amount).toBe(rounded.amount);
        break;
      }
      default:
        throw new Error('Unsupported operation ' + op);
    }
  },
);
