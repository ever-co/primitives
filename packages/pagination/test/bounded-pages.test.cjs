// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { keysetLimit } = require('../dist/index.cjs');
test.each([
  [1,1000,0],
  [200,1000,0],
  [200,1000,4],
  [200,1000,5],
  [500,1000,0],
  [500,1000,1],
  [500,1000,2],
  [600,1000,0],
  [600,1000,1],
  [600,1000,2],
  [800,1000,1],
  [800,1000,2],
  [50,1000,50],
])('bounded batches of %i for %i rows from page %i', (size, total, page) => {
  const limit = keysetLimit(size);
  expect(limit).toBe(Math.min(size, 500));
  const rows = Array.from({length: total}, (_, i) => i);
  const offset = page * limit;
  const first = rows.slice(offset, offset + limit);
  const second = rows.slice(offset + limit, offset + 2 * limit);
  expect([...first, ...second]).toEqual(rows.slice(offset, offset + 2 * limit));
  expect(keysetLimit(limit)).toBe(limit);
});
