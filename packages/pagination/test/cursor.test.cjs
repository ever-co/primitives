// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { CursorCodec, encodeKeysetCursor, decodeKeysetCursor, keysetLimit } = require('../dist/index.cjs');
const { isDomainError } = require('@ever-co/errors');
const examples = require('../../../spec/pagination/vectors/pagination.json');

function refusal(fn, code) {
  try { fn(); } catch (error) {
    expect(isDomainError(error)).toBe(true);
    expect(error.code).toBe(code);
    return;
  }
  throw Error('Expected ' + code);
}

test.each(examples)('wire example %# $op', v => {
  switch (v.op) {
    case 'row': {
      const cursor = CursorCodec.encode(v.sortValue, v.id, v.sort);
      expect(cursor).toBe(v.cursor);
      expect(CursorCodec.decodeForSort(v.cursor, v.sort ?? [])).toEqual({
        sortValue: v.sortValue, id: v.id, fingerprint: v.fingerprint,
      });
      return;
    }
    case 'keyset': {
      const position = { updatedAt: v.updatedAt, id: v.id };
      expect(encodeKeysetCursor(position)).toBe(v.cursor);
      expect(decodeKeysetCursor(v.cursor)).toEqual(position);
      return;
    }
    case 'invalidRow': return refusal(() => CursorCodec.decode(v.cursor), v.error);
    case 'invalidKeyset': return refusal(() => decodeKeysetCursor(v.cursor), v.error);
    case 'limit': return expect(keysetLimit(v.limit)).toBe(v.expected);
    default: throw Error('Unknown wire example');
  }
});

test('rejects a changed sort but accepts an omitted legacy fingerprint', () => {
  const keys = [{ field: 'name', direction: 'DESC' }];
  refusal(() => CursorCodec.decodeForSort(examples[0].cursor, keys), 'QUERY_CURSOR_SORT_MISMATCH');
  const cursor = CursorCodec.encode(new Date('2026-01-02T03:04:05Z'), 123);
  expect(CursorCodec.decodeForSort(cursor, keys)).toEqual({ sortValue: '2026-01-02T03:04:05.000Z', id: '123' });
  expect(CursorCodec.decode(CursorCodec.encode(null, 'i')).sortValue).toBe('');
});

test('rejects unusable input before minting cursors', () => {
  for (const id of ['', null, undefined, {}, '\ud800']) refusal(() => CursorCodec.encode('x', id), 'VALIDATION_FAILED');
  for (const value of ['x'.repeat(383), '🌿'.repeat(128), new Date(NaN), '\udc00']) {
    refusal(() => CursorCodec.encode(value, 'i'), 'VALIDATION_FAILED');
  }
  refusal(() => encodeKeysetCursor({ updatedAt: '2026-02-29 01:02:03', id: 'invalid' }), 'VALIDATION_FAILED');
  refusal(() => CursorCodec.decode('fGm'), 'QUERY_CURSOR_INVALID');
});

test('preserves timestamp precision and rejects profile substitution', () => {
  const position = { updatedAt: '2026-02-01 10:30:10.000001', id: '00000000-0000-0000-0000-000000000001' };
  const token = encodeKeysetCursor(position);
  expect(token).not.toBe(encodeKeysetCursor({ ...position, updatedAt: '2026-02-01 10:30:10.000002' }));
  refusal(() => CursorCodec.decode(token), 'QUERY_CURSOR_INVALID');
  refusal(() => decodeKeysetCursor(CursorCodec.encode('v', '1')), 'QUERY_CURSOR_INVALID');
  for (const value of [undefined, NaN, Infinity, -Infinity]) expect(keysetLimit(value)).toBe(200);
});

test('rejects duplicate JSON keys, unknown fields and a token with nonzero unused bits', () => {
  const valid = examples.find(v => v.op === 'keyset');
  const wire = Buffer.from(valid.cursor, 'base64url').toString('utf8');
  for (const text of [' ' + wire, wire.replace('{', '{"v":1,'), wire.replace('{', '{"extra":1,')]) {
    refusal(() => decodeKeysetCursor(Buffer.from(text).toString('base64url')), 'QUERY_CURSOR_INVALID');
  }
  expect(CursorCodec.encode('', 'i')).toBe('fGk');
  refusal(() => CursorCodec.decode('fGl'), 'QUERY_CURSOR_INVALID');
});

test('rejects ambiguous order descriptions and malformed canonical encodings', () => {
  for (const field of ['', '-name', 'a,b']) {
    refusal(() => CursorCodec.encode('v', 'i', [{ field, direction: 'ASC' }]), 'VALIDATION_FAILED');
  }
  refusal(() => CursorCodec.fingerprint([{ field: 'name', direction: 'UP' }]), 'VALIDATION_FAILED');
  refusal(() => CursorCodec.decode(Buffer.from([0xc3, 0x28, 124, 105]).toString('base64url')), 'QUERY_CURSOR_INVALID');
});
