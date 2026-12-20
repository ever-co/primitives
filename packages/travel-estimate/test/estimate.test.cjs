// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { estimateTravelSeconds } = require('../dist/index.cjs');
const rows = require('../../../spec/travel-estimate/vectors/estimates.json');

test.each(rows)('$id', ({ distanceMm, id, seconds, ...policy }) => {
  const run = () => estimateTravelSeconds(distanceMm, policy);
  if (seconds === null) expect(run).toThrow(RangeError);
  else expect(run()).toBe(seconds);
});

const policy = { speedMetersPerHour: 30000, detourPermille: 1150, minSeconds: 30, maxSeconds: 500 };

test('only safe integer distances', () => {
  for (const bad of [-1, 0.1, null, false, NaN, Infinity, '0', undefined, 2 ** 53]) {
    expect(() => estimateTravelSeconds(bad, policy)).toThrow(RangeError);
  }
});

test.each(Object.keys(policy))('%s must fit an unsigned 32-bit integer', key => {
  for (const bad of [-1, 0.1, null, false, NaN, Infinity, '0', undefined, 2 ** 32]) {
    expect(() => estimateTravelSeconds(1, { ...policy, [key]: bad })).toThrow(RangeError);
  }
});

test('zero bounds produce a canonical zero even under clamping', () => {
  const zero = { ...policy, minSeconds: -0, maxSeconds: -0 };
  expect(estimateTravelSeconds(-0, zero)).toBe(0);
  expect(estimateTravelSeconds(1, zero)).toBe(0);
});

test('rejects missing policy values', () => {
  for (const bad of [null, undefined, {}, [], Object.create(policy)]) {
    expect(() => estimateTravelSeconds(5, bad)).toThrow(RangeError);
  }
});
