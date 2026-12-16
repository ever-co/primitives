// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD


const api = require('../dist/index.cjs');
const vectors = require('../../../spec/regex-safety/vectors/patterns.json');

test('match the portable decision and reason for every case', () => {
  const reasons = new Set();
  for (const [pattern, caseInsensitive, reason] of vectors) {
    const options = Object.freeze({ caseInsensitive });
    const verdict = api.sanitizeRegExp(pattern, options);
    expect(verdict.safe).toBe(reason === null);
    expect(verdict.reason ?? null).toBe(reason);
    if (reason === null) {
      expect(verdict.source).toBe('^(?:' + pattern + ')$');
    } else {
      reasons.add(reason);
      expect(verdict.detail).toEqual(expect.any(String));
      expect(verdict).not.toHaveProperty('source');
    }
  }
  expect(vectors).toHaveLength(2663);
  expect([...reasons].sort()).toEqual(Object.values(api.PatternRejection).sort());
});

test('return the same immutable-input decision through every entry point', () => {
  for (const pattern of ['', 'hello', '^[0-9]{2}$', 'café', 'x'.repeat(257)]) {
    const options = Object.freeze({ caseInsensitive: false });
    const first = api.analyzePattern(pattern, { ...options, maxLength: 256 });
    expect(api.describePattern(pattern, options)).toEqual(first);
    expect(api.isSafePattern(pattern, options)).toBe(first.safe);
    expect(api.sanitizeRegExp(pattern, options)).toMatchObject(first);
    expect(api.describePattern(pattern, options)).toEqual(first);
  }
  expect(api.RULE_MAX_MATCH_INPUT).toBe(512);
  expect(api.RULE_MAX_PATTERN_LENGTH).toBe(256);
  expect(Object.isFrozen(api.RULE_MATCHES_PATTERN_OPTIONS)).toBe(true);
});

test('the default policy checks case-insensitive matches', () => {
  const example = vectors.find(([pattern, flag, reason]) =>
    flag && reason !== null && vectors.some(([other, mode, r]) => other === pattern && !mode && r === null));
  expect(example).toBeDefined();
  const [pattern] = example;
  expect(api.describePattern(pattern).safe).toBe(false);
  expect(api.describePattern(pattern, api.RULE_MATCHES_PATTERN_OPTIONS).safe).toBe(true);
});
