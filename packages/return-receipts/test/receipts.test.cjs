// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { planReturnReceipt } = require('../dist/index.cjs');
const cases = require('../../../spec/return-receipts/vectors/receipts.json');

test.each(cases)('$name', ({ input, expected, code }) => {
  const prior = structuredClone(input);
  if (code) {
    expect(() => planReturnReceipt(input)).toThrow(expect.objectContaining({ code }));
  } else {
    expect(planReturnReceipt(input)).toStrictEqual(expected);
    expect(planReturnReceipt({ ...input, lines: [...input.lines].reverse() })).toStrictEqual(expected);
  }
  expect(input).toStrictEqual(prior);
});

const invalid = (input) => {
  expect(() => planReturnReceipt(input)).toThrow(
    expect.objectContaining({ code: 'RETURN_INVALID_INPUT' }),
  );
};
const { lines, deliveries } = cases[0].input;

test.each([undefined, null, 0, '5', {}, false, []])('invalid shape %p', (value) => {
  invalid(value);
  invalid({ lines: value, deliveries });
  invalid({ lines, deliveries: value });
  invalid({ lines: [value], deliveries });
  invalid({ lines, deliveries: [value] });
  invalid({ lines: [{ ...lines[0], requested: value === '5' ? 5 : value }], deliveries });
});

test('requires own data fields and dense rows without calling getters', () => {
  invalid({ lines, deliveries: new Array(1) });
  invalid({ lines: [Object.create(lines[0])], deliveries });
  invalid({ lines, deliveries: [{ id: 'a', received: '1' }] });
  const read = jest.fn(() => '1');
  invalid({
    lines,
    deliveries: [Object.defineProperty({ ...deliveries[0] }, 'received', { get: read })],
  });
  invalid({ lines: Object.defineProperty([], 0, { get: read }), deliveries });
  expect(read).not.toHaveBeenCalled();
});

test('splitting a valid delivery conserves both counts and the return totals', () => {
  const next = planReturnReceipt({ lines, deliveries: [{ id: 'a', received: '1.1', damaged: '0.5' }] });
  const result = planReturnReceipt({
    lines: [{ ...lines[0], ...next.updates[0] }],
    deliveries: [{ id: 'a', received: '1.9', damaged: '0.5' }],
  });
  expect(result).toStrictEqual(planReturnReceipt({ lines, deliveries }));
});
