// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { Money, RoundingMode } = require('../dist/index.cjs');

/**
 * An oracle that never divides the amount by the increment.
 *
 * The strategy under test counts whole steps with an integer division and resolves the remainder.
 * This oracle finds the two multiples of the step that surround the amount with a doubling search
 * and a bisection - multiplications and comparisons only - then ranks those two candidates by
 * their cross-multiplied distance. A quotient truncated at a guard scale cannot hide here: a step
 * count that is too small is rejected by the distance of the multiple above it.
 */

/**
 * @param value Any signed scaled integer.
 * @returns Its magnitude.
 */
function magnitude(value) {
  return value < 0n ? -value : value;
}

/**
 * Reads a decimal into signed scaled units without the package's parser.
 *
 * @param text The decimal text.
 * @returns The units and the scale as a bigint pair.
 */
function unitsOf(text) {
  const negative = text.startsWith('-');
  const body = negative ? text.slice(1) : text;
  const [whole, fraction = ''] = body.split('.');
  const units = BigInt(`${whole}${fraction}`);

  return { units: negative ? -units : units, scale: BigInt(fraction.length) };
}

/**
 * @param units Signed scaled units.
 * @param scale The scale those units are expressed at.
 * @returns The canonical decimal text.
 */
function unitsToText(units, scale) {
  const places = Number(scale);
  const digits = magnitude(units).toString().padStart(places + 1, '0');
  const whole = digits.slice(0, digits.length - places);
  const fraction = digits.slice(digits.length - places).replace(/0+$/, '');

  return `${units < 0n ? '-' : ''}${whole}${fraction ? `.${fraction}` : ''}`;
}

/**
 * The greatest number of whole steps whose multiple still fits into the amount.
 *
 * @param amount Unsigned scaled units of the amount.
 * @param step Unsigned scaled units of the step.
 * @returns The lower candidate step count.
 */
function candidateCount(amount, step) {
  let low = 0n;
  let high = 1n;

  while (high * step <= amount) {
    high *= 2n;
  }

  while (low + 1n < high) {
    const middle = (low + high) / 2n;

    if (middle * step <= amount) {
      low = middle;
    } else {
      high = middle;
    }
  }

  return low;
}

/**
 * @param amount Signed scaled units of the amount.
 * @param step Signed scaled units of the increment.
 * @param mode The rounding mode name.
 * @returns The signed step count, or ROUNDING_REQUIRED when the mode forbids an implicit rounding.
 */
function oracleSteps(amount, step, mode) {
  const absolute = magnitude(amount);
  const size = magnitude(step);

  if (mode === 'NONE' && absolute % size !== 0n) {
    return 'ROUNDING_REQUIRED';
  }

  const low = candidateCount(absolute, size);
  const high = low + 1n;
  // Distances doubled so that "nearer" is an integer comparison, never a division.
  const lowGap = 2n * (absolute - low * size);
  const highGap = 2n * (high * size - absolute);

  let steps;

  if (lowGap === 0n) {
    steps = low;
  } else if (mode === 'DOWN') {
    steps = low;
  } else if (mode === 'UP') {
    steps = high;
  } else if (lowGap > highGap) {
    steps = high;
  } else if (highGap > lowGap) {
    steps = low;
  } else if (mode === 'HALF_UP') {
    steps = high;
  } else {
    steps = low % 2n === 0n ? low : high;
  }

  return amount < 0n ? -steps : steps;
}

const MODES = Object.keys(RoundingMode);

describe('quantising to an increment against an independent oracle', () => {
  test.each(MODES)('narrow cash steps agree for %s', (mode) => {
    for (let cents = 0; cents <= 600; cents += 5) {
      for (let stepCents = 1; stepCents <= 25; stepCents += 1) {
        for (const amountSign of [1, -1]) {
          for (const stepSign of [1, -1]) {
            const amountText = `${amountSign < 0 ? '-' : ''}${(cents / 100).toFixed(2)}`;
            const incrementText = `${stepSign < 0 ? '-' : ''}${(stepCents / 100).toFixed(2)}`;
            const amountUnits = BigInt(amountSign * cents);
            const stepUnits = BigInt(stepSign * stepCents);
            const expected = oracleSteps(amountUnits, stepUnits, mode);

            if (expected === 'ROUNDING_REQUIRED') {
              expect(() =>
                Money.of(amountText, 'USD').roundToIncrement(incrementText, RoundingMode[mode]),
              ).toThrow(expect.objectContaining({ code: 'ROUNDING_REQUIRED' }));
              continue;
            }

            const roundedUnits = expected * magnitude(stepUnits);
            const { rounded, difference } = Money.of(amountText, 'USD').roundToIncrement(
              incrementText,
              RoundingMode[mode],
            );

            expect(rounded.amount).toBe(unitsToText(roundedUnits, 2n));
            expect(difference.amount).toBe(unitsToText(roundedUnits - amountUnits, 2n));
            expect(Money.of(amountText, 'USD').add(difference).amount).toBe(rounded.amount);
          }
        }
      }
    }
  });

  test.each(MODES)('steps wider than any guard scale agree for %s', (mode) => {
    for (const width of ['1000000', '100000000', '10000000000', '1000000000000']) {
      for (const amount of [
        '0.01',
        '-0.01',
        '0',
        '999999999999.99',
        '499999999999.99',
        '1000000000000.01',
        '-1000000000000.01',
        '500000000000',
      ]) {
        const parsed = unitsOf(amount);
        const increment = unitsOf(width);
        const scale = parsed.scale > increment.scale ? parsed.scale : increment.scale;
        const amountUnits = parsed.units * 10n ** (scale - parsed.scale);
        const stepUnits = increment.units * 10n ** (scale - increment.scale);
        const expected = oracleSteps(amountUnits, stepUnits, mode);

        if (expected === 'ROUNDING_REQUIRED') {
          expect(() =>
            Money.of(amount, 'USD').roundToIncrement(width, RoundingMode[mode]),
          ).toThrow(expect.objectContaining({ code: 'ROUNDING_REQUIRED' }));
          continue;
        }

        const roundedUnits = expected * magnitude(stepUnits);
        const { rounded, difference } = Money.of(amount, 'USD').roundToIncrement(
          width,
          RoundingMode[mode],
        );

        expect(rounded.amount).toBe(unitsToText(roundedUnits, scale));
        expect(difference.amount).toBe(unitsToText(roundedUnits - amountUnits, scale));
        expect(rounded.toMinorUnits() % magnitude(stepUnits)).toBe(0n);
      }
    }
  });

  it('never moves an exact multiple, whatever the mode or the width', () => {
    for (const mode of MODES) {
      for (const width of ['0.05', '1', '1000000', '1000000000000']) {
        for (const multiple of [1n, -1n, 3n, -7n, 40n]) {
          const increment = unitsOf(width);
          const roundedUnits = multiple * increment.units;
          const amount = unitsToText(roundedUnits, increment.scale);
          const { rounded, difference } = Money.of(amount, 'USD').roundToIncrement(
            width,
            RoundingMode[mode],
          );

          expect(rounded.amount).toBe(amount);
          expect(difference.amount).toBe('0');
        }
      }
    }
  });
});
