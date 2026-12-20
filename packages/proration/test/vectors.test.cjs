// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { prorateChange } = require('../dist/index.cjs');
const vectors = require('../../../spec/proration/vectors/changes.json');

const baseline = vectors.cases[0].input;
const invalid = expect.objectContaining({ code: 'PRORATION_INVALID_INPUT' });

test.each(vectors.cases)('$name', ({ input, expected }) => {
  const immutable = Object.freeze({ ...input });
  expect(prorateChange(immutable)).toStrictEqual(expected);
  expect(prorateChange({ ...input, metadata: 'ignored' })).toStrictEqual(expected);
});

test.each(vectors.errors)('refuse $name', ({ input, code }) => {
  expect(() => prorateChange(input)).toThrow(expect.objectContaining({ code }));
});

test.each(Object.keys(baseline))('require a named data field %s', (key) => {
  const record = { ...baseline };
  delete record[key];
  expect(() => prorateChange(record)).toThrow(invalid);
  Object.setPrototypeOf(record, baseline);
  expect(() => prorateChange(record)).toThrow(invalid);
  const get = jest.fn(() => baseline[key]);
  Object.defineProperty(record, key, { get });
  expect(() => prorateChange(record)).toThrow(invalid);
  expect(get).not.toHaveBeenCalled();
});

test.each([null, undefined, [], false, ''])('refuse non-record %#', (input) => {
  expect(() => prorateChange(input)).toThrow(invalid);
});

test.each([
  { previous: 0 },
  { next: 1n },
  { decimals: NaN },
  { currency: ['USD'] },
  { periodMs: 1.5 },
  { remainingMs: -0.5 },
  { remainingMs: Infinity },
  { periodMs: '1' },
])('refuse an invalid field %#', (change) => {
  expect(() => prorateChange({ ...baseline, ...change })).toThrow(invalid);
});
