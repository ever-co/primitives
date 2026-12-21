// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { retryDelayMs } = require('../dist/index.cjs');
const rows = require('../../../spec/retry-delay/vectors/delays.json');

test.each(rows)('$name', ({ plan, attempt, jitter, expected, code }) => {
  const before = structuredClone({ plan, jitter });
  if (code) expect(() => retryDelayMs(plan, attempt, jitter)).toThrow(expect.objectContaining({ code }));
  else expect(retryDelayMs(plan, attempt, jitter)).toBe(expected);
  expect({ plan, jitter }).toStrictEqual(before);
});

const plan = Object.freeze({ delaysMs: Object.freeze([1]), maxAttempts: 3 });

test('rejects malformed or incomplete plans', () => {
  for (const bad of [null, {}, { maxAttempts: 3.2, delaysMs: [1] }, { ...plan, delaysMs: '1' },
    { ...plan, delaysMs: new Array(2) }, { ...plan, delaysMs: [1.5] }, { ...plan, delaysMs: [Infinity] }]) {
    expect(() => retryDelayMs(bad, 1)).toThrow(expect.objectContaining({ code: 'RETRY_INVALID_PLAN' }));
  }
});

test('rejects noninteger attempts and incomplete jitter', () => {
  for (const count of [NaN, Infinity, 1.5, '2', null]) {
    expect(() => retryDelayMs(plan, count)).toThrow(expect.objectContaining({ code: 'RETRY_INVALID_ATTEMPT' }));
  }
  for (const jitter of [null, false, {}, { fraction: 0 }, { sample: 0 }, { fraction: NaN, sample: 0 },
    { fraction: 1, sample: Infinity }, { fraction: 0, sample: '0' }]) {
    expect(() => retryDelayMs(plan, 1, jitter)).toThrow(expect.objectContaining({ code: 'RETRY_INVALID_JITTER' }));
  }
});

test('normalizes negative zero', () => {
  expect(retryDelayMs({ maxAttempts: 2, delaysMs: [-0] }, 1)).toBe(0);
});
