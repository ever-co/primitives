// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { slugify, slugViolation, truncateSlug, slugHash } = require('../dist/index.cjs');
const { isDomainError } = require('@ever-co/errors');
const cases = require('../../../spec/slug/vectors/slug.json');

test.each(cases)('portable case %# $op', ({ op, input, expected, profile, minLength, maxLength }) => {
  switch (op) {
    case 'normalize': return expect(slugify(input, profile)).toBe(expected);
    case 'check': return expect(slugViolation(input, { minLength, maxLength })).toBe(expected);
    case 'truncate': return expect(truncateSlug(input, maxLength)).toBe(expected);
    case 'hash': return expect(slugHash(input)).toBe(expected);
    default: throw Error('Unknown operation');
  }
});

test('reject invalid inputs, bounds and profiles with the public error code', () => {
  for (const fn of [
    () => slugify(null, 'fold'), () => slugify('value'), () => slugify('a', 'unknown'),
    () => slugify('\ud800', 'identifier'), () => slugHash('\udc00'), () => slugViolation(null),
    () => slugViolation('a', null), () => slugViolation('a', []), () => slugViolation('a', { minLength: 0 }),
    () => slugViolation('a', { minLength: 4, maxLength: 2 }), () => truncateSlug('a--b', 3),
    () => truncateSlug('a', -1), () => truncateSlug('a', 1.1), () => truncateSlug('', Infinity),
    () => truncateSlug('a', Number.MAX_SAFE_INTEGER + 1),
  ]) {
    try { fn(); } catch (error) {
      expect(isDomainError(error)).toBe(true);
      expect(error.code).toBe('VALIDATION_FAILED');
      continue;
    }
    throw Error('Expected refusal');
  }
});

test('truncation preserves valid nonempty segments at every cut', () => {
  const value = 'a-bc-d-efghi-jk';
  for (let i = 1; i <= value.length + 1; i++) {
    const prefix = truncateSlug(value, i);
    expect(prefix.length).toBeLessThanOrEqual(i);
    expect(value.startsWith(prefix)).toBe(true);
    expect(slugViolation(prefix)).toBeNull();
  }
});

test('normalization remains stable across long runs and repeated calls', () => {
  const raw = '𐐒'.repeat(10000) + 'café' + '_—--- '.repeat(10000) + ' 😀B';
  for (const profile of ['compact', 'separated', 'identifier', 'international', 'fold']) {
    const normalized = slugify(raw, profile);
    expect(slugify(normalized, profile)).toBe(normalized);
    if (profile !== 'fold') expect(slugViolation(normalized)).toBeNull();
  }
});
