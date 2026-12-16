// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { createHash } = require('node:crypto');
const { stableStringify } = require('../dist/index.cjs');

test('binary64 canonical text stays compatible with the shared digest', () => {
  const values = [-0, 1e-7, 1e-6, 1e20, 1e21, Number.MIN_VALUE, Number.MAX_VALUE, 2 ** 53, 1.005, Math.PI];
  let state = 0x9e3779b9;
  const next = () => state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
  const bytes = Buffer.alloc(8);
  for (let i = 0; i < 8192; i++) {
    bytes.writeUInt32BE(next(), 0);
    bytes.writeUInt32BE(next(), 4);
    const n = bytes.readDoubleBE();
    if (Number.isFinite(n)) values.push(n);
  }
  expect(values).toHaveLength(8199);
  const text = values.map(value => stableStringify(value)).join('|');
  expect(createHash('sha256').update(text).digest('hex'))
    .toBe('03fef7036c4015bd118c416c8e8cf8073136bee14b79bc485fbf66831ff60bc2');
});
