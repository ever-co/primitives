// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const assert = require('node:assert/strict');
const api = require('../dist/index.cjs');
const examples = require('../../../spec/quantity/vectors/examples.json');

const MAX_UNITS = Number.MAX_SAFE_INTEGER;

function verify(run, expected) {
  if (typeof expected === 'string') {
    assert.throws(run, { code: expected });
  } else {
    assert.equal(run(), expected);
  }
}

test.each(examples.add)('add %id', ({ left, right, expected }) => {
  verify(() => api.add(left, right), expected);
});

test.each(examples.subtract)('subtract %id', ({ from, take, expected }) => {
  verify(() => api.subtract(from, take), expected);
});

test.each(examples.sum)('sum %id', ({ values, expected }) => {
  verify(() => api.sum(values), expected);
});

test.each(examples.compare)('compare %id', ({ left, right, expected }) => {
  verify(() => api.compare(left, right), expected);
});

test.each(examples.negate)('negate %id', ({ value, expected }) => {
  verify(() => api.negate(value), expected);
});

test.each(examples.multiplyRatio)('multiplyRatio %id', ({ value, numerator, denominator, expected }) => {
  verify(() => api.multiplyRatio(value, numerator, denominator), expected);
});

test.each(examples.divideUnits)('divideUnits %id', ({ total, parts, expected }) => {
  if (typeof expected === 'string') assert.throws(() => api.divideUnits(total, parts), { code: expected });
  else assert.deepEqual(api.divideUnits(total, parts), expected);
});

test.each(examples.allocate)('allocate %id', ({ total, weights, expected }) => {
  if (typeof expected === 'string') assert.throws(() => api.allocate(total, weights), { code: expected });
  else assert.deepEqual(api.allocate(total, weights), expected);
});

test('arithmetic is exact and conserves units on every small pair', () => {
  let checked = 0;
  for (let left = -9; left <= 9; left++) {
    for (let right = -9; right <= 9; right++) {
      const total = api.add(left, right);
      expect(total).toBe(left + right);
      expect(api.subtract(total, [right])).toBe(left);
      expect(api.sum([left, right])).toBe(total);
      expect(api.compare(left, right) + api.compare(right, left)).toBe(0);
      expect(api.negate(api.negate(left))).toBe(left);
      expect(api.subtract(0, [right])).toBe(api.negate(right));
      checked += 6;
    }
  }
  for (const values of [[], [1], [1, 2, 3], [1, -1], [5, 5, -5, -5], [1, 2, 3, 4, 5]]) {
    const taken = values.reduce((carry, value) => carry + value, 0);
    expect(api.sum(values)).toBe(taken);
    expect(api.subtract(100, values)).toBe(100 - taken);
    checked += 2;
  }
  for (const value of [-MAX_UNITS, -1, 0, 1, MAX_UNITS]) {
    expect(api.negate(api.negate(value))).toBe(value);
    expect(api.add(value, api.negate(value))).toBe(0);
    expect(api.compare(value, value)).toBe(0);
    checked += 3;
  }
  expect(checked).toBe(2193);
});

test('a ratio and a split answer in exact units', () => {
  expect(api.multiplyRatio(MAX_UNITS, MAX_UNITS, MAX_UNITS)).toBe(MAX_UNITS);
  expect(api.multiplyRatio(MAX_UNITS, 2, 2)).toBe(MAX_UNITS);
  assert.throws(() => api.multiplyRatio(MAX_UNITS, MAX_UNITS, 1), { code: 'INVALID_QUANTITY' });
  assert.throws(() => api.multiplyRatio(MAX_UNITS, 1, 2), { code: 'INVALID_QUANTITY' });
  expect(api.multiplyRatio(0, MAX_UNITS, 3)).toBe(0);

  let checked = 0;
  for (let value = -9; value <= 9; value++) {
    for (let parts = 1; parts <= 9; parts++) {
      const lots = api.divideUnits(value, parts);
      expect(lots.length).toBe(parts);
      expect(lots.reduce((carry, lot) => carry + lot, 0)).toBe(value);
      expect(Math.max(...lots) - Math.min(...lots)).toBe(value % parts === 0 ? 0 : 1);
      checked += 3;
    }
    for (const weights of [[1], [1, 1], [1, 2, 3], [3, 1], [0, 1], [5, 5, 1]]) {
      const weightTotal = weights.reduce((carry, weight) => carry + weight, 0);
      const lots = api.allocate(value, weights);
      expect(lots.length).toBe(weights.length);
      expect(lots.reduce((carry, lot) => carry + lot, 0)).toBe(value);
      weights.forEach((weight, index) => {
        if (weight === 0) expect(lots[index]).toBe(0);
        // a lot never differs from the floor of its exact share by a whole unit
        const floor = Math.floor((value * weight) / weightTotal);
        expect(lots[index] - floor).toBeGreaterThanOrEqual(0);
        expect(lots[index] - floor).toBeLessThanOrEqual(1);
      });
      checked += 3;
    }
    expect(api.divideUnits(value, 1)).toEqual([value]);
    expect(api.allocate(value, [1])).toEqual([value]);
    expect(api.multiplyRatio(value, 2, 2)).toBe(value);
    expect(api.multiplyRatio(value, 1, 1)).toBe(value);
    checked += 3;
  }
  expect(checked).toBe(19 * (27 + 18 + 3));
});

test('arithmetic refuses a count this runtime cannot hold exactly', () => {
  for (const wide of [
    MAX_UNITS + 1, -(MAX_UNITS + 1), Number.MAX_VALUE, -Number.MAX_VALUE,
    Number.NaN, Number.POSITIVE_INFINITY, Number.EPSILON, 1.5, '5', null, undefined, NaN
  ]) {
    assert.throws(() => api.add(wide, 0), { code: 'INVALID_QUANTITY' });
    assert.throws(() => api.add(0, wide), { code: 'INVALID_QUANTITY' });
    assert.throws(() => api.subtract(wide, []), { code: 'INVALID_QUANTITY' });
    assert.throws(() => api.subtract(0, [wide]), { code: 'INVALID_QUANTITY' });
    assert.throws(() => api.sum([0, wide]), { code: 'INVALID_QUANTITY' });
    assert.throws(() => api.compare(wide, 0), { code: 'INVALID_QUANTITY' });
    assert.throws(() => api.compare(0, wide), { code: 'INVALID_QUANTITY' });
    assert.throws(() => api.negate(wide), { code: 'INVALID_QUANTITY' });
    assert.throws(() => api.multiplyRatio(wide, 1, 1), { code: 'INVALID_QUANTITY' });
    assert.throws(() => api.divideUnits(wide, 1), { code: 'INVALID_QUANTITY' });
    assert.throws(() => api.allocate(wide, [1]), { code: 'INVALID_QUANTITY' });
  }
  assert.throws(() => api.add(MAX_UNITS, 1), { code: 'INVALID_QUANTITY' });
  assert.throws(() => api.subtract(0, [MAX_UNITS + 1]), { code: 'INVALID_QUANTITY' });
  assert.throws(() => api.sum([1, '2']), { code: 'INVALID_QUANTITY' });
  assert.throws(() => api.sum('1,2'), { code: 'INVALID_QUANTITY' });
  assert.throws(() => api.subtract(5, 5), { code: 'INVALID_QUANTITY' });
  assert.equal(api.add(MAX_UNITS, -1), MAX_UNITS - 1);
  assert.equal(api.negate(MAX_UNITS), -MAX_UNITS);
  assert.equal(api.sum([]), 0);
  assert.equal(api.subtract(MAX_UNITS, []), MAX_UNITS);
});

test('a fold is refused at the step that leaves the range, not by its final total', () => {
  assert.throws(() => api.sum([MAX_UNITS, 1, -1]), { code: 'INVALID_QUANTITY' });
  assert.equal(api.sum([MAX_UNITS, -1, 1]), MAX_UNITS);
  assert.throws(() => api.subtract(0, [1, MAX_UNITS]), { code: 'INVALID_QUANTITY' });
  assert.equal(api.subtract(0, [MAX_UNITS, -1]), -(MAX_UNITS - 1));
});

test('a ratio that does not divide and a divisor the operation cannot use are refused', () => {
  assert.throws(() => api.multiplyRatio(1, 1, 2), { code: 'INVALID_QUANTITY' });
  assert.throws(() => api.multiplyRatio(4503599627370495, 1, 2), { code: 'INVALID_QUANTITY' });
  assert.throws(() => api.multiplyRatio(1, 1, 0), { code: 'INVALID_QUANTITY' });
  assert.throws(() => api.multiplyRatio(1, 1, -1), { code: 'INVALID_QUANTITY' });
  assert.throws(() => api.multiplyRatio(MAX_UNITS, 2, 1), { code: 'INVALID_QUANTITY' });
  assert.throws(() => api.divideUnits(5, 0), { code: 'INVALID_QUANTITY' });
  assert.throws(() => api.divideUnits(MAX_UNITS + 1, 1), { code: 'INVALID_QUANTITY' });
  assert.throws(() => api.allocate(5, []), { code: 'INVALID_QUANTITY' });
  assert.throws(() => api.allocate(5, [0, 0]), { code: 'INVALID_QUANTITY' });
  assert.throws(() => api.allocate(5, [-1]), { code: 'INVALID_QUANTITY' });
  assert.throws(() => api.allocate(5, [MAX_UNITS, MAX_UNITS]), { code: 'INVALID_QUANTITY' });
  assert.throws(() => api.allocate(5, '1,2'), { code: 'INVALID_QUANTITY' });
});

test('a negative arithmetic result re-enters the stock boundary as a refusal', () => {
  const balance = Object.freeze({ onHand: 10, held: 0, protected: 0 });
  const reversal = api.subtract(0, [4]);
  expect(reversal).toBe(-4);
  assert.throws(() => api.applyStockChange(balance, { kind: 'hold', units: reversal }), { code: 'INVALID_QUANTITY' });
  const movement = api.add(3, 1);
  expect(api.applyStockChange(balance, { kind: 'hold', units: movement })).toEqual({ onHand: 10, held: 4, protected: 0 });
  expect(balance).toEqual({ onHand: 10, held: 0, protected: 0 });
});
