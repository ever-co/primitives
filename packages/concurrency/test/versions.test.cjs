// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const {
  VERSION_PROPERTY, IF_MATCH_HEADER, VERSIONED_METADATA_KEY, VERSION_EXPECTATION_PROPERTY, parseIfMatch,
  parseEntityTag, parseEntityVersion, formatEntityTag, versionFromResolverArgs, resolveExpectedVersion,
  evaluateVersionPrecondition, evaluateVersionedWrite, isReadOnlyMethod, matchesExpectation, bumpVersion,
} = require('../dist/index.cjs');
const cases = require('../../../spec/concurrency/vectors/versions.json');

test.each(cases.headers)('header %#', ({ value, expected }) => {
  expect(parseIfMatch(value)).toEqual(expected);
});
test.each(cases.values)('stored value and tag %#', ({ value, tag, stored }) => {
  expect(parseEntityTag(value)).toBe(tag);
  expect(parseEntityVersion(value)).toBe(stored);
  if (tag !== null) expect(parseEntityTag(formatEntityTag(tag))).toBe(tag);
});
test.each(cases.preconditions)('precondition %#', ({ input, expected }) => {
  expect(evaluateVersionPrecondition(input)).toEqual(expected);
});
test.each(cases.resolve)('write predicate %#', async ({ expectation, current, expected, reads }) => {
  const read = jest.fn(async () => current);
  expect(await resolveExpectedVersion(expectation, read)).toBe(expected);
  expect(read).toHaveBeenCalledTimes(reads);
});
test.each(cases.writes)('write result %#', ({ input, expected }) => {
  expect(evaluateVersionedWrite(input)).toEqual(expected);
});
test('preserves host metadata and read methods', () => {
  expect([VERSION_PROPERTY, IF_MATCH_HEADER, VERSIONED_METADATA_KEY, VERSION_EXPECTATION_PROPERTY])
    .toEqual(['version', 'if-match', 'VERSIONED_METADATA', 'versionExpectation']);
  for (const method of ['GET', 'head', 'Options']) expect(isReadOnlyMethod(method)).toBe(true);
  for (const method of ['POST', 'PATCH', '', undefined]) expect(isReadOnlyMethod(method)).toBe(false);
});
test('reads nested version data before the top level and rejects coercion', () => {
  expect(versionFromResolverArgs({ input: { version: 2 }, version: 3 })).toBe('2');
  expect(versionFromResolverArgs({ input: null, version: 3 })).toBe('3');
  expect(versionFromResolverArgs({ version: false })).toBe('false');
  expect(versionFromResolverArgs(null)).toBeUndefined();
  const get = jest.fn(() => '3');
  for (const args of [
    { version: [3] }, { version: { toString: get } },
    Object.defineProperty({ version: 3 }, 'input', { get }), Object.defineProperty({}, 'version', { get }),
  ]) {
    expect(parseIfMatch(versionFromResolverArgs(args))).toEqual({ status: 'invalid', reason: 'malformed' });
  }
  expect(get).not.toHaveBeenCalled();
});
test('stale versions cannot be widened during a read', async () => {
  const expectation = { wildcard: false, versions: [2, 1] };
  const expected = await resolveExpectedVersion(expectation, async () => {
    expectation.wildcard = true;
    expectation.versions.push(4);
    return 4;
  });
  expect(expected).toBe(2);
  expect(await resolveExpectedVersion(expectation, async () => 4)).toBeNull();
  expect(matchesExpectation(expectation, 4)).toBe(false);
});
test('surfaces read failures without guessing a write predicate', async () => {
  await expect(resolveExpectedVersion({ wildcard: true, versions: [] }, async () => { throw Error('unavailable'); }))
    .rejects.toThrow('unavailable');
});
test('checks overflow before a write and refuses unsafe revisions', () => {
  for (const n of [Number.MAX_SAFE_INTEGER, 2 ** 53, Infinity]) {
    expect(() => bumpVersion(n)).toThrow(expect.objectContaining({ code: 'VERSION_EXHAUSTED' }));
  }
  expect(() => formatEntityTag(0)).toThrow(expect.objectContaining({ code: 'VERSION_INVALID' }));
  for (const invalid of [0, -1, 0.5, NaN, undefined]) expect(bumpVersion(invalid)).toBe(1);
  expect(matchesExpectation({ wildcard: true, versions: [] }, NaN)).toBe(false);
  expect(matchesExpectation({ wildcard: true, versions: [] }, 2 ** 53)).toBe(false);
});
test('deduplicates in first-seen order for long lists', () => {
  const ids = Array.from({ length: 8000 }, (_, i) => i + 1);
  expect(parseIfMatch([...ids, ...ids].join(',')).expectation.versions).toEqual(ids);
});
