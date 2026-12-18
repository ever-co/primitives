// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { Money, RoundingMode } = require('../dist/index.cjs');
const cases = require('../../../spec/money/vectors/money.json');

test.each(cases)(
  '$label',
  ({ op, amount, currency, decimals, mode, scale, weights, divisor, factor, increment, expected, error }) => {
    const strategyMode = mode === undefined ? RoundingMode.HALF_UP : RoundingMode[mode];
    if (mode !== undefined) expect(RoundingMode[mode]).toBeDefined();

    const run = () => {
      // The value is built inside the case: a case can be refused before the operation runs, by the
      // same contract the operation reads.
      const value = decimals === undefined ? Money.of(amount, currency) : Money.of(amount, currency, decimals);
      switch (op) {
        case 'round':
          return value.round(strategyMode).amount;
        case 'multiply':
          return value.multiply(factor, { scale, mode: strategyMode }).amount;
        case 'divide':
          return value.divide(divisor, { scale, mode: strategyMode }).amount;
        case 'allocate':
          return value.allocate(weights).map((part) => part.amount);
        case 'roundToIncrement': {
          const { rounded, difference } = value.roundToIncrement(increment, strategyMode);
          // The correction the caller records has to bring the original amount to the rounded one.
          expect(value.add(difference).amount).toBe(rounded.amount);
          return { rounded: rounded.amount, difference: difference.amount };
        }
        default:
          throw new Error('Unsupported operation ' + op);
      }
    };

    if (error) {
      expect(run).toThrow(expect.objectContaining({ code: error }));
      return;
    }

    expect(run()).toEqual(expected);
  },
);
