// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { summarizeReactions } = require('../dist/index.cjs');
const cases = require('../../../spec/reaction-summary/vectors/summary.json');

test.each(cases)('$name', ({ rows, recordIds, viewerId, expected, code }) => {
  rows.forEach(Object.freeze);
  Object.freeze(rows);
  Object.freeze(recordIds);
  const read = () => summarizeReactions(rows, recordIds, viewerId);
  if (code) expect(read).toThrow(expect.objectContaining({ code }));
  else expect(read()).toStrictEqual(expected);
});

test('rejects invalid inputs even outside the requested records', () => {
  const valid = { recordId: 'other', emoji: 'like', actorId: 'reader', occurredAtMs: null };
  const invalid = (rows, ids = [], viewer = null) =>
    expect(() => summarizeReactions(rows, ids, viewer))
      .toThrow(expect.objectContaining({ code: 'REACTION_INPUT_INVALID' }));
  for (const key of Object.keys(valid)) {
    const row = { ...valid };
    delete row[key];
    invalid([row]);
  }
  for (const time of [0.1, NaN, Infinity, -Infinity, '10']) invalid([{ ...valid, occurredAtMs: time }]);
  for (const key of ['actorId', 'emoji', 'recordId']) invalid([{ ...valid, [key]: 1 }]);
  invalid([null]);
  invalid([[]]);
  invalid(null);
  invalid([], {});
  invalid([], [0]);
  invalid([], [], false);
});

test('projects only indexes and leaves host-owned data untouched', () => {
  const item = {
    recordId: 'r', actorId: 'reader', emoji: '+', occurredAtMs: 1,
    get profile() { throw new Error('unexpected lookup'); },
  };
  expect(summarizeReactions([item], ['r'])).toStrictEqual([
    { recordId: 'r', emoji: '+', rowIndexes: [0], viewerIndex: null },
  ]);
});
