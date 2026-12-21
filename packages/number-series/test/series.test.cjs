// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { planNumberSeries } = require('../dist/index.cjs');
const cases = require('../../../spec/number-series/vectors/series.json');

test.each(cases)('$name', ({ input, expected, code }) => {
  const prior = structuredClone(input);
  if (code) {
    expect(() => planNumberSeries(input)).toThrow(expect.objectContaining({ code }));
  } else {
    expect(planNumberSeries(input)).toStrictEqual(expected);
  }
  expect(input).toStrictEqual(prior);
});

const { input } = cases[0];
function invalid(value) {
  expect(() => planNumberSeries(value)).toThrow(
    expect.objectContaining({ code: 'SERIES_INVALID_INPUT' }),
  );
}

test('reads only own data fields', () => {
  for (const value of [null, 1, 'a', Object.assign([], input), Object.create(input)]) invalid(value);
  for (const key of Object.keys(input)) {
    invalid(
      Object.defineProperty({ ...input }, key, {
        get() {
          throw Error('unexpected getter');
        },
      }),
    );
  }
  invalid({
    ...input,
    action: 'advance',
    get target() {
      throw Error('unexpected getter');
    },
  });
});

test('rejects non-serializable values', () => {
  for (const value of [Infinity, NaN, 1n, undefined, {}, true]) {
    for (const key of ['nextValue', 'step', 'padding', 'prefix', 'at', 'lastResetAt']) {
      invalid({ ...input, [key]: value });
    }
  }
  invalid({ ...input, prefix: '\ud800' });
});

test('maximum padding counts digits only and negative zero becomes zero', () => {
  const result = planNumberSeries({ ...input, padding: 1024, nextValue: -0 });
  expect(result.observed.nextValue).toBe(0);
  expect(result.issued).toStrictEqual({ value: 0, formatted: 'R-' + '0'.repeat(1024) });
});

test('a stale observation of the same counter cannot be used after the first commit', () => {
  const snapshot = { ...input, nextValue: 2, lastResetAt: '2028-02-29T23:59:59.999Z' };
  const winner = planNumberSeries(snapshot);
  const stale = planNumberSeries(snapshot);
  expect(winner.replacement.nextValue).toBe(stale.observed.nextValue);
  expect(winner.replacement.lastResetAt).not.toBe(stale.observed.lastResetAt);
  const retry = planNumberSeries({ ...snapshot, ...winner.replacement });
  expect(retry.period).toBe('unchanged');
  expect(retry.issued.value).toBe(2);
  const tomorrow = planNumberSeries({
    ...snapshot,
    ...retry.replacement,
    at: '2028-03-02T00:00:00.000Z',
  });
  expect(tomorrow.issued.value).toBe(1);
});

test('small and large steps preserve the skipped amount after an advance', () => {
  for (const step of [1, 2, 7, 1000, 1000000000]) {
    const first = planNumberSeries({ ...input, step });
    const target = first.replacement.nextValue + 1;
    const advance = planNumberSeries({
      ...input,
      step,
      ...first.replacement,
      action: 'advance',
      target,
    });
    const second = planNumberSeries({ ...input, step, ...advance.replacement });
    expect(second.issued.value).toBe(target);
    expect(second.replacement.nextValue).toBe(input.nextValue + 2 * step + 1);
    expect(second.replacement.lastResetAt).toBe(first.replacement.lastResetAt);
  }
});
