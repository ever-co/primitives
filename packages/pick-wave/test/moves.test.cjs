// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { decidePickWave } = require('../dist/index.cjs');
const cases = require('../../../spec/pick-wave/vectors/moves.json');

test.each(cases)('$name', ({ input, expected, code }) => {
  const prior = structuredClone(input);
  if (code) {
    expect(() => decidePickWave(input)).toThrow(expect.objectContaining({ code }));
  } else {
    expect(decidePickWave(input)).toStrictEqual(expected);
  }
  expect(input).toStrictEqual(prior);
});

test.each([
  null, undefined, [], false, {},
  { status: 'DRAFT', action: 'release', binned: Array(2) },
  { status: 'IN_PROGRESS', action: 'complete', lists: ['PICKED'], lines: 'SHORT' },
  { status: 'RELEASED', action: 'cancel', lines: [undefined] },
  { status: 'PICKED', action: 'close', lists: undefined },
  { status: 'DRAFT', action: 'release', binned: null },
  { status: 'DRAFT', action: 'release', binned: undefined },
])('invalid request %p', input => {
  expect(() => decidePickWave(input)).toThrow(expect.objectContaining({ code: 'PICK_WAVE_INVALID_INPUT' }));
});

test('each refusal belongs to its own call', () => {
  const input = Object.freeze({ action: 'start', status: 'DRAFT' });
  const result = decidePickWave(input);
  result.reason = 'changed';
  expect(decidePickWave(input)).toStrictEqual({ reason: 'WAVE_ILLEGAL_TRANSITION' });
});
