// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { planBulk } = require('../dist/index.cjs');
const rows = require('../../../spec/bulk/vectors/requests.json');

test.each(rows)('$name', ({ request, limits, expected, code }) => {
  const before = structuredClone({ request, limits });
  if (code) expect(() => planBulk(request, limits)).toThrow(expect.objectContaining({ code }));
  else expect(planBulk(request, limits)).toStrictEqual(expected);
  expect({ request, limits }).toStrictEqual(before);
});

test('rejects excess before looking at items', () => {
  const items = Array.from({ length: 500 }, () => ({}));
  expect(planBulk({ items }).pending).toHaveLength(500);
  items.push({});
  Object.defineProperty(items, 0, {
    get() {
      throw Error('item read');
    },
  });
  expect(() => planBulk({ items })).toThrow(
    expect.objectContaining({
      code: 'BULK_LIMIT_EXCEEDED',
      details: { limit: 500, actual: 501 },
    }),
  );
});

test('no inherited requirements, sparse positions or accessor reads', () => {
  const bad = {
    get id() {
      throw Error('id read');
    },
    op: 'update',
  };
  const inherited = Object.assign(Object.create({ id: 1 }), { op: 'delete' });
  const items = [
    bad,
    inherited,
    {
      get op() {
        throw Error('op read');
      },
    },
    {},
  ];
  items.length = 5;
  const result = planBulk({ items });
  expect(result.pending).toStrictEqual([{ index: 3, operation: 'upsert' }]);
  expect(result.issues).toStrictEqual([
    { index: 0, reason: 'missingField', field: 'id' },
    { index: 1, reason: 'missingField', field: 'id' },
    { index: 2, reason: 'invalidOperation', field: 'op' },
    { index: 4, reason: 'invalidItem', field: null },
  ]);
});

test('policy belongs to the host and request data cannot replace it', () => {
  const request = { items: [{ op: 'delete' }], required: { delete: [] }, cap: 2 };
  expect(planBulk(request).strategy).toBe('refuse');
  const limits = {
    get cap() {
      throw Error('cap read');
    },
  };
  expect(() => planBulk(request, limits)).toThrow(
    expect.objectContaining({ code: 'BULK_INVALID_LIMITS' }),
  );
});

test('a plan never retains item values or embeds an unknown operation', () => {
  const marker = 'do not echo this value';
  const request = { items: [{ op: marker }, { id: marker }], atomic: undefined, mode: undefined };
  const result = planBulk(request);
  expect(JSON.stringify(result)).not.toContain(marker);
  request.items.reverse();
  expect(result.pending).toStrictEqual([{ index: 1, operation: 'upsert' }]);
});

test('all ordered subsets are either accounted for or held back atomically', () => {
  for (let mask = 0; mask < 256; mask++) {
    const items = Array.from({ length: 8 }, (_, i) => ((mask >> i) & 1 ? {} : null));
    const partial = planBulk({ items });
    const atomic = planBulk({ items, atomic: true });
    const positions = [...partial.pending, ...partial.issues].map((row) => row.index).sort();
    expect(positions).toStrictEqual([0, 1, 2, 3, 4, 5, 6, 7]);
    expect(atomic.issues).toStrictEqual(partial.issues);
    expect(atomic.pending.length).toBe(mask === 255 ? 8 : 0);
  }
});
