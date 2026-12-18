// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const assert = require('node:assert/strict');
const api = require('../dist/index.cjs');
const { decimal, reverse, actions, stock, plans } = require('../../../spec/quantity/vectors/examples.json');

const codes = new Set(['INVALID_SCALE', 'INVALID_QUANTITY', 'INVALID_BALANCE', 'INVALID_ACTION', 'UNAVAILABLE', 'HOLD_MISSING']);
const refused = (expected) => typeof expected === 'string' && codes.has(expected);

const balance = ([onHand, held, reserved]) => ({ onHand, held, protected: reserved });
const change = ([kind, units]) => ({ kind, units });

function verify(run, expected) {
  if (typeof expected === 'string') {
    assert.throws(run, { code: expected });
  } else {
    assert.deepEqual(run(), Array.isArray(expected) ? balance(expected) : expected);
  }
}

test.each(decimal)('decimal %#', (value, scale, expected) => {
  verify(() => api.toBaseUnits(value, scale), expected);
  if (typeof expected === 'number') {
    const [whole, fraction = ''] = value.split('.');
    expect(api.fromBaseUnits(expected, scale)).toBe(scale ? whole + '.' + fraction.padEnd(scale, '0') : whole);
  }
});

test.each(reverse)('reverse %#', (units, scale, expected) => {
  if (refused(expected)) {
    verify(() => api.fromBaseUnits(units, scale), expected);
    return;
  }
  expect(api.fromBaseUnits(units, scale)).toBe(expected);
  expect(expected.split('.')[1] ?? '').toHaveLength(scale);
  expect(api.toBaseUnits(expected, scale)).toBe(units);
});

// An action pair is checked where it is applied: kind, then quantity, then capacity.
test.each(actions)('action %s %i', (kind, units, expected) => {
  const roomy = kind === 'hold'
    ? Object.freeze({onHand: 9007199254740991, held: 0, protected: 0})
    : Object.freeze({onHand: 9007199254740991, held: 9007199254740991, protected: 0});
  if (expected === 'ACCEPT') {
    const after = api.applyStockChange(roomy, {kind, units});
    expect(after.protected).toBe(0);
    expect(after.held).toBe(kind === 'hold' ? units : 9007199254740991 - units);
    return;
  }
  verify(() => api.applyStockChange(roomy, {kind, units}), expected);
  verify(() => api.planStockChanges(roomy, [{kind, units}]), expected);
});

test.each(stock)('stock $id', ({before, action, expected}) => {
  const snapshot = Object.freeze(balance(before));
  const command = Object.freeze(change(action));
  verify(() => api.applyStockChange(snapshot, command), expected);
  verify(() => api.planStockChanges(snapshot, [command]), expected);
});

test.each(plans)('plan $id', ({before, actions, expected}) => {
  const snapshot = Object.freeze(balance(before));
  const commands = Object.freeze(actions.map(action => Object.freeze(change(action))));
  verify(() => api.planStockChanges(snapshot, commands), expected);
  expect(snapshot).toEqual(balance(before));
});

test('exhaustive small balances conserve units, including inverses and shortages', () => {
  let checked = 0;
  for (let onHand = 0; onHand <= 10; onHand++) {
    for (let held = 0; held <= onHand; held++) {
      for (let floor = 0; floor <= onHand - held; floor++) {
        const before = Object.freeze({onHand, held, protected: floor});
        const free = onHand - held - floor;
        assert.equal(api.availableUnits(before), free);
        for (const kind of ['hold', 'release', 'consume']) {
          for (let units = 1; units <= 11; units++) {
            checked++;
            const apply = () => api.applyStockChange(before, {kind, units});
            if (units > (kind === 'hold' ? free : held)) {
              assert.throws(apply, {code: kind === 'hold' ? 'UNAVAILABLE' : 'HOLD_MISSING'});
              continue;
            }
            const after = apply();
            assert.notEqual(after, before);
            assert.equal(after.protected, floor);
            assert.equal(after.onHand, onHand - (kind === 'consume' ? units : 0));
            assert.equal(after.held, held + (kind === 'hold' ? units : -units));
            assert.equal(api.availableUnits(after), free + (kind === 'hold' ? -units : kind === 'release' ? units : 0));
            if (kind !== 'consume') {
              const inverse = kind === 'hold' ? 'release' : 'hold';
              assert.deepEqual(api.applyStockChange(after, {kind: inverse, units}), before);
            }
          }
        }
      }
    }
  }
  expect(checked).toBe(9438);
});

test('an out-of-contract action is refused before any capacity is consulted', () => {
  const roomy = (kind) => kind === 'hold'
    ? {onHand: 9007199254740991, held: 0, protected: 0}
    : {onHand: 9007199254740991, held: 9007199254740991, protected: 0};
  for (const units of [0, -1, -9007199254740991, 9007199254740992, 10 ** 18, 2 ** 63]) {
    for (const kind of ['hold', 'release', 'consume']) {
      verify(() => api.applyStockChange(roomy(kind), {kind, units}), 'INVALID_QUANTITY');
    }
  }
  for (const kind of ['sell', 'Hold', '', 'transfer']) {
    for (const units of [1, 0, -1, 9007199254740992]) {
      verify(() => api.applyStockChange(roomy('hold'), {kind, units}), 'INVALID_ACTION');
    }
  }
});

test('reverse conversion reports exactly the requested scale, never wider', () => {
  for (let scale = 0; scale <= 12; scale++) {
    for (const units of [0, 1, 10, 1234567890123456, 9007199254740990, 9007199254740991]) {
      const text = api.fromBaseUnits(units, scale);
      expect((text.split('.')[1] ?? '').length).toBe(scale);
      expect(api.toBaseUnits(text, scale)).toBe(units);
    }
  }
});

test('round trip the entire supported scale range at both integer limits', () => {
  for (let scale = 0; scale <= 12; scale++) {
    for (let n = 0; n < 128; n++) {
      for (const units of [n, Number.MAX_SAFE_INTEGER - n]) {
        const text = api.fromBaseUnits(units, scale);
        assert.equal(api.toBaseUnits(text, scale), units);
      }
    }
  }
});

test('untyped callers receive stable errors without coercion', () => {
  const before = balance([3, 0, 1]);
  for (const value of [null, {}, false, undefined, '2', NaN, Infinity, -1, 0.1, 2 ** 53]) {
    verify(() => api.fromBaseUnits(value, 2), 'INVALID_QUANTITY');
    verify(() => api.availableUnits({...before, held: value}), 'INVALID_BALANCE');
    verify(() => api.applyStockChange(before, {kind:'hold', units:value}), 'INVALID_QUANTITY');
    verify(() => api.fromBaseUnits(0, value), 'INVALID_SCALE');
    verify(() => api.toBaseUnits('0', value), 'INVALID_SCALE');
  }
  for (const input of [null, 1, {}, ['1'], '9'.repeat(100000)]) {
    verify(() => api.toBaseUnits(input, 0), 'INVALID_QUANTITY');
  }
  verify(() => api.planStockChanges(null, []), 'INVALID_BALANCE');
  verify(() => api.planStockChanges(before, null), 'INVALID_ACTION');
  verify(() => api.applyStockChange(before, null), 'INVALID_ACTION');
  verify(() => api.planStockChanges(before, Array(1)), 'INVALID_ACTION');
  expect(api.planStockChanges(before, [])).not.toBe(before);
});
