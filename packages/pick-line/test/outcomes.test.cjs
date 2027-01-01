// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { decidePickLine } = require('../dist/index.cjs');
const cases = require('../../../spec/pick-line/vectors/outcomes.json');

test.each(cases)('$name', ({ input, expected, code }) => {
  const prior = structuredClone(input);
  if (code) {
    expect(() => decidePickLine(input)).toThrow(expect.objectContaining({ code }));
  } else {
    expect(decidePickLine(input)).toStrictEqual(expected);
  }
  expect(input).toStrictEqual(prior);
});

test.each([
  null, undefined, [], false, {},
  { status: 'PENDING', action: 'pick', requested: '1.000000', amount: undefined },
  { status: 'SHORT', action: 'substitute', requested: '1.000000', amount: '1.000000', hasVariant: 'true' },
  { status: 'toString', action: 'skip', requested: '1.000000' },
])('rejects invalid request %#', request => {
  expect(() => decidePickLine(request)).toThrow(expect.objectContaining({ code: 'PICK_LINE_INVALID_INPUT' }));
});

test('each pick conserves the requested units', () => {
  for (let taken = 0; taken <= 100; taken++) {
    const amount = '0.' + String(taken).padStart(6, '0');
    const result = decidePickLine({ status: 'PENDING', action: 'pick', requested: '0.000100', amount });
    expect(result.next).toBe(taken === 100 ? 'PICKED' : 'SHORT');
    expect(result.picked).toBe(amount);
    expect(result.short).toBe('0.' + String(100 - taken).padStart(6, '0'));
  }
});
