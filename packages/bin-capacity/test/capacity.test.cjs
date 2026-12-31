// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { checkBinCapacity } = require('../dist/index.cjs');
const cases = require('../../../spec/bin-capacity/vectors/capacity.json');

test.each(cases)('$name', ({ input, expected, code }) => {
  const prior = structuredClone(input);
  if (code) {
    expect(() => checkBinCapacity(input)).toThrow(expect.objectContaining({ code }));
  } else {
    expect(checkBinCapacity(input)).toStrictEqual(expected);
  }
  expect(input).toStrictEqual(prior);
});

test.each([null, undefined, [], false, {}, { requested: 1 }])('malformed request %p', input => {
  expect(() => checkBinCapacity(input)).toThrow(expect.objectContaining({ code: 'BIN_INVALID_REQUEST' }));
});

const capacity = { quantity: '3', unitDeclared: true };

test.each([1, '3', [], {}, { quantity: '3' }, { ...capacity, unitDeclared: 1 }])('malformed capacity %p', value => {
  expect(() => checkBinCapacity({ requested: '2', capacity: value }))
    .toThrow(expect.objectContaining({ code: 'BIN_INVALID_CAPACITY' }));
});

test('rejects numeric factors without coercion', () => {
  expect(() => checkBinCapacity({ requested: '2', capacity, factor: 1 }))
    .toThrow(expect.objectContaining({ code: 'BIN_INVALID_FACTOR' }));
});
