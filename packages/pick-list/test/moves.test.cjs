// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { countPickListLines, decidePickList } = require('../dist/index.cjs');
const cases = require('../../../spec/pick-list/vectors/moves.json');

test.each(cases)('$name', ({ input, expected, code }) => {
  const prior = structuredClone(input);
  if (code) {
    expect(() => decidePickList(input)).toThrow(expect.objectContaining({ code }));
  } else {
    expect(decidePickList(input)).toStrictEqual(expected);
  }
  expect(input).toStrictEqual(prior);
});

test('counts pending work, partial picks and withdrawals independently', () => {
  const lines = Object.freeze(['PENDING', 'SHORT', 'SHORT', 'PICKED', 'SKIPPED', 'CANCELED']);
  expect(countPickListLines(lines)).toStrictEqual({ lineCount: 6, pickedCount: 3, shortCount: 3, pendingCount: 1 });
});

test.each([null, undefined, 'PICKED', Array(2), [false], ['PICKED', 'CLOSED']])
('rejects invalid line sets %#', value => {
  expect(() => countPickListLines(value)).toThrow(expect.objectContaining({ code: 'PICK_LIST_INVALID_INPUT' }));
});

test.each([
  null, undefined, [], false, {},
  { status: 'PENDING', action: 'complete', lines: undefined },
  { status: 'ASSIGNED', action: 'cancel', lines: Array(2) },
  { status: 'PENDING', action: 'assign', hasPicker: 'true' },
])('rejects invalid request %#', request => {
  expect(() => decidePickList(request)).toThrow(expect.objectContaining({ code: 'PICK_LIST_INVALID_INPUT' }));
});

test('reading lines after a request agrees with supplying them initially', () => {
  for (const action of ['cancel', 'complete']) {
    const request = Object.freeze({ action, status: 'IN_PROGRESS' });
    const first = decidePickList(request);
    expect(first).toStrictEqual({ need: 'lines' });
    const withLines = { ...request, [first.need]: Object.freeze(['CANCELED', 'SHORT']) };
    const result = decidePickList(withLines);
    expect(result).toStrictEqual(decidePickList({ ...request, lines: ['CANCELED', 'SHORT'] }));
    expect(result.need).toBeUndefined();
  }
});
