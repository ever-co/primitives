// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const api = require('../dist/index.cjs');
const { createHash } = require('node:crypto');
const cases = require('../../../spec/idempotency/vectors/requests.json');

test.each(cases.plans)('retry plan %#', ({ input, expected }) => {
  expect(api.planIdempotentRequest(input)).toEqual(expected);
});
for (const [family, build] of [['http', api.buildRequestHash], ['graphql', api.buildGraphqlRequestHash]]) {
  test.each(cases[family])(family + ' request %#', async ({ input, canonical, hash }) => {
    const before = JSON.stringify(input);
    const sync = jest.fn(text => createHash('sha256').update(text).digest('hex'));
    expect(build(input, sync)).toBe(hash);
    expect(sync).toHaveBeenCalledWith(canonical);
    expect(await build(input)).toBe(hash);
    expect(JSON.stringify(input)).toBe(before);
  });
}
test.each(cases.caps)('response %#', ({ body, cap, expected }) => {
  expect(api.serializeResponseForStorage(body, cap)).toEqual(expected);
});
test.each(cases.retention)('retention %#', (input, expected) => {
  expect(api.clampRetentionSeconds(input)).toBe(expected);
});
test('retains the original public transport constants', () => {
  expect([api.IDEMPOTENCY_KEY_HEADER, api.IDEMPOTENCY_REPLAYED_HEADER, api.IDEMPOTENCY_ORIGINAL_REQUEST_HEADER,
    api.RETRY_AFTER_HEADER, api.IDEMPOTENT_METADATA_KEY, api.IDEMPOTENCY_KEY_MEMBER])
    .toEqual(['idempotency-key', 'Idempotency-Replayed', 'Idempotency-Original-Request',
      'Retry-After', 'IDEMPOTENT_METADATA', 'idempotencyKey']);
  expect(api.isSafeMethod('head')).toBe(true);
  expect(api.isSafeMethod('OPTIONS')).toBe(true);
  expect(api.isSafeMethod('POST')).toBe(false);
  expect(api.normalizeIdempotencyKey([' abc ', 'def'])).toBe('abc');
  expect(api.isValidIdempotencyKey('a'.repeat(7))).toBe(false);
  expect(api.isValidIdempotencyKey('a'.repeat(8))).toBe(true);
  expect(api.isValidIdempotencyKey('a'.repeat(256))).toBe(false);
});
test('preserves repeated query order and does not inherit special member names', () => {
  const keys = ['constructor', '__proto__', 'toString', 'hasOwnProperty'];
  for (const key of keys) {
    expect(api.canonicalizeQuery(key + '=1&' + key + '=2')).toBe(JSON.stringify({ [key]: ['1', '2'] }));
  }
  expect(api.canonicalizePath('/abc#f?x')).toBe('/abc');
});
test('uses only own retry keys at the two supported levels', () => {
  const input = { idempotencyKey: 'nested-key' };
  expect(api.idempotencyKeyFromResolverArgs({ input, idempotencyKey: 'root-key' })).toBe('nested-key');
  expect(api.idempotencyKeyFromResolverArgs({ input: {}, idempotencyKey: 'root-key' })).toBe('root-key');
  expect(api.idempotencyKeyFromResolverArgs(Object.create(input))).toBeUndefined();
  expect(api.idempotencyKeyFromResolverArgs({ input: { idempotencyKey: null }, idempotencyKey: 'root-key' })).toBeNull();
});
test('rejects invalid input without calling accessors', () => {
  const get = jest.fn(() => 'read');
  const obj = Object.defineProperty({}, 'idempotencyKey', { enumerable: true, get });
  const loop = {}; loop.self = loop;
  for (const item of [obj, loop, 1n, new Map(), NaN, Array(100000), new Date(NaN)]) {
    expect(() => api.stableStringify(item)).toThrow(expect.objectContaining({ code: 'IDEMPOTENCY_REQUEST_INVALID' }));
  }
  expect(() => api.idempotencyKeyFromResolverArgs(obj)).toThrow();
  expect(get).not.toHaveBeenCalled();
});
test('handles dates, undefined members and UTF-8 bytes consistently', () => {
  expect(api.stableStringify({ d: new Date(0), b: undefined, a: [undefined, 1] }))
    .toBe('{"a":[null,1],"d":"1970-01-01T00:00:00.000Z"}');
  expect(api.canonicalizeBody({ rawBody: new TextEncoder().encode('{"z":2,"a":1}') })).toBe('{"a":1,"z":2}');
  expect(() => api.canonicalizeBody({ rawBody: new Uint8Array([255]) })).toThrow();
  expect(api.canonicalizeBody({ rawBody: new Uint8Array([239, 187, 191, 97]) })).toBe('\uFEFFa');
});
test('refuses unusable providers and replay data', () => {
  for (const value of ['abc', 'A'.repeat(64), 'x'.repeat(64)]) {
    expect(() => api.buildRequestHash({}, () => value)).toThrow(expect.objectContaining({ code: 'IDEMPOTENCY_HASH_FAILED' }));
  }
  const circular = {}; circular.s = circular;
  for (const body of [Symbol('symbol'), () => true, circular, 1n]) {
    expect(api.serializeResponseForStorage(body)).toEqual({ dropped: true });
  }
  expect(api.serializeResponseForStorage('ok', NaN)).toEqual({ dropped: true });
  expect(api.serializeResponseForStorage('x'.repeat(api.MAX_STORED_RESPONSE_BYTES))).toEqual({ dropped: true });
  for (const delay of [NaN, Infinity, -Infinity]) {
    const claim = { outcome: 'IN_FLIGHT', retryAfterMs: delay };
    expect(api.planIdempotentRequest({ key: 'valid-key', claim })).toEqual({ action: 'IN_FLIGHT', retryAfterMs: 0 });
    expect(api.clampRetentionSeconds(delay)).toBeUndefined();
  }
});
test('uses only unambiguous replay instants and fails closed on malformed outcomes', () => {
  const key = 'valid-key';
  for (const createdAt of ['2026-03-01T10:00:00', 'invalid', new Date(NaN)]) {
    const claim = { outcome: 'REPLAYED', record: { createdAt } };
    expect(api.planIdempotentRequest({ key, claim }).replayedAt).toBeUndefined();
  }
  for (const claim of [null, { outcome: ['CLAIMED'] }, { outcome: false }, {}]) {
    expect(api.planIdempotentRequest({ key, claim })).toEqual({ action: 'IN_FLIGHT', retryAfterMs: 0 });
  }
});
