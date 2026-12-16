// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD
const assert = require('node:assert/strict');
const { DomainError } = require('@ever-co/errors');
const { sortableId, isSortableId, uuidV4, isUuidV4 } = require('../dist/index.cjs');
const vectors = require('../../../spec/ids/vectors/ids.json');

const ALPHABET = '0123456789ABCDEFGHJKMNPQRSTVWXYZ';

function encodeCrockford(value, chars) {
  const out = [];
  for (let i = 0; i < chars; i++) {
    const shift = (chars - 1 - i) * 5;
    const idx = Number((value >> BigInt(shift)) & 31n);
    out.push(ALPHABET[idx]);
  }
  return out.join('');
}
const failure = code => err => err instanceof DomainError && err.code === code;

test.each(vectors)('vector %# $op', v => {
  const run = () => {
    switch (v.op) {
      case 'sortableId': return sortableId(v.timestampMs, v.entropy, v.prefix);
      case 'uuidV4': return uuidV4(v.entropy);
      case 'isSortableId': return isSortableId(v.value, v.prefix);
      case 'isUuidV4': return isUuidV4(v.value);
      default: throw new Error('Unsupported vector operation');
    }
  };
  if (v.error) assert.throws(run, failure(v.error));
  else assert.equal(run(), v.expected);
});

test('each bit occupies its own position in the canonical 128-bit representation', () => {
  for (let bit = 0; bit < 128; bit++) {
    const input = 1n << BigInt(bit);
    const time = Number(input >> 80n);
    const entropy = Uint8Array.from({ length: 10 }, (_, i) =>
      Number((input >> BigInt((9 - i) * 8)) & 255n));
    const key = sortableId(time, entropy, 'evt');
    assert.equal(key, 'evt_' + encodeCrockford(input, 26));
    assert.ok(isSortableId(key, 'evt'));
    assert.equal(isSortableId(key), false);
  }
});

test('different milliseconds sort in order even when all entropy bits decrease', () => {
  for (const time of [1, 32, 1024, 2 ** 32, 2 ** 47, 2 ** 48 - 1]) {
    const prefix = 'a' + '1'.repeat(31);
    assert.ok(sortableId(time - 1, Array(10).fill(255), prefix) < sortableId(time, Array(10).fill(0), prefix));
  }
});

test('500 distinct event inputs remain distinct in the same millisecond', () => {
  const keys = new Set();
  for (let i = 0; i < 500; i++) {
    const entropy = new Uint8Array(10);
    new DataView(entropy.buffer).setUint16(8, i);
    const id = sortableId(1000, entropy, 'evt');
    assert.match(id, /^evt_[0-9A-HJKMNP-TV-Z]{26}$/);
    keys.add(id);
  }
  assert.equal(keys.size, 500);
  const later = sortableId(2000, new Uint8Array(10), 'evt');
  for (const id of keys) assert.ok(id.slice(0, 14) < later.slice(0, 14));
});

test('time and prefix are checked before the entropy', () => {
  for (const time of [-1, 2 ** 48, 1.5, NaN, Infinity, '0', null]) {
    assert.throws(() => sortableId(time, [], '_'), failure('ID_TIMESTAMP_INVALID'));
  }
  for (const prefix of [null, 1, ['evt'], '1abc', 'a-b', 'A', 'a'.repeat(33), 'evt\n', 'evt_']) {
    assert.throws(() => sortableId(0, [], prefix), failure('ID_PREFIX_INVALID'));
    assert.equal(isSortableId('evt_' + '0'.repeat(26), prefix), false);
  }
});

test('both constructors reject sparse, malformed and out-of-range bytes', () => {
  for (const [size, make] of [[10, bytes => sortableId(0, bytes)], [16, uuidV4]]) {
    for (const bad of [null, {}, '0'.repeat(size), Array(size), new Uint16Array(size), new Uint8Array(size + 1)]) {
      assert.throws(() => make(bad), failure('ID_ENTROPY_INVALID'));
    }
    for (const byte of [-1, 256, 1.5, NaN, Infinity, null, false, '0']) {
      assert.throws(() => make([byte, ...Array(size - 1).fill(0)]), failure('ID_ENTROPY_INVALID'));
    }
  }
});

test('both constructors leave views and frozen arrays unchanged', () => {
  const input = new Uint8Array(20).fill(255);
  const bytes = input.subarray(2, 18);
  const frozen = Object.freeze([...bytes]);
  assert.equal(uuidV4(bytes), uuidV4(frozen));
  assert.equal(sortableId(0, bytes.subarray(6)), sortableId(0, frozen.slice(6)));
  assert.deepEqual([...input], Array(20).fill(255));
});

test('UUID version and variant preserve every available random bit', () => {
  for (let i = 0; i <= 255; i++) {
    const id = uuidV4(new Uint8Array(16).fill(i));
    assert.ok(isUuidV4(id));
    const bytes = Buffer.from(id.replaceAll('-', ''), 'hex');
    assert.equal(bytes[6], 64 + i % 16);
    assert.equal(bytes[8], 128 + i % 64);
    assert.ok(bytes.every((v, j) => j === 6 || j === 8 || v === i));
  }
});

test('predicates never coerce objects or accept trailing data', () => {
  for (const value of [null, {}, 0, Symbol(), { toString() { throw new Error('coerced'); } }]) {
    assert.equal(isSortableId(value), false);
    assert.equal(isUuidV4(value), false);
  }
  assert.equal(isSortableId('0'.repeat(26) + '\n'), false);
  assert.equal(isUuidV4(uuidV4(new Uint8Array(16)) + '\n'), false);
});
