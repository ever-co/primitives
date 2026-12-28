// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { selectOutboxHeads: select } = require('../dist/index.cjs');
const cases = require('../../../spec/outbox-heads/vectors/selection.json');

test.each(cases)('$name', ({ candidates, limit, nowMs, expected, code }) => {
  const snapshot = structuredClone(candidates);
  const run = () => select(candidates, limit, nowMs);
  if (code) expect(run).toThrow(expect.objectContaining({ code }));
  else {
    const chosen = run();
    expect(chosen).toEqual(expected);
    expect(Object.isFrozen(chosen)).toBe(true);
  }
  expect(candidates).toEqual(snapshot);
});

const key = 'items';
const candidate = { partition: key, availableAtMs: 1 };

test('only removing an unfinished head exposes its successor', () => {
  const delayed = { partition: key, availableAtMs: 9 };
  expect(select([delayed, candidate], 1, 8)).toEqual([]);
  expect(select([delayed, candidate], 1, 9)).toEqual([0]);
  expect(select([candidate], 1, 9)).toEqual([0]);
});

test('rejects invalid snapshots and holes even at zero capacity', () => {
  for (const input of [null, {}, false, new Array(1), [null], [[]], [{}], [{ ...candidate, partition: 0 }]]) {
    expect(() => select(input, 0, 0)).toThrow(expect.objectContaining({ code: 'OUTBOX_CANDIDATE_INVALID' }));
  }
});

test('does not coerce timestamps, absent availability or limits', () => {
  for (const value of [undefined, '1', false, 0.1, Infinity, NaN]) {
    expect(() => select([], value, 0)).toThrow(expect.objectContaining({ code: 'OUTBOX_LIMIT_INVALID' }));
    expect(() => select([], 1, value)).toThrow(expect.objectContaining({ code: 'OUTBOX_TIME_INVALID' }));
    expect(() => select([{ partition: key, availableAtMs: value }], 1, 0))
      .toThrow(expect.objectContaining({ code: 'OUTBOX_TIME_INVALID' }));
  }
});

test('matches first occurrence lookup on every four-row combination', () => {
  const choices = ['A', 'B'].flatMap(partition =>
    [null, 1, 2].map(availableAtMs => ({ partition, availableAtMs })));
  const indices = [0, 1, 2, 3];
  let checks = 0;
  for (let n = 0; n < choices.length ** 4; n++) {
    const rows = indices.map(i => choices[Math.floor(n / choices.length ** i) % choices.length]);
    const first = indices.filter(i => rows.findIndex(row => row.partition === rows[i].partition) === i);
    for (const now of [0, 1, 2]) {
      const due = first.filter(i => (rows[i].availableAtMs ?? 0) <= now);
      for (const limit of [0, 1, 2]) {
        const selected = select(rows, limit, now);
        if (selected.join() !== due.slice(0, limit).join()) {
          throw new Error(JSON.stringify({ rows, now, limit, selected, due }));
        }
        checks++;
      }
    }
  }
  expect(checks).toBe(11664);
});
