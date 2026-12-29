// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const api = require('../dist/index.cjs');
const vectors = require('../../../spec/query/vectors/connections.json');

test.each(vectors.cursors)('offset $offset has exactly one spelling', ({ offset, cursor }) => {
  expect(api.encodeOffsetCursor(offset)).toBe(cursor);
  expect(api.readCursorOffset(cursor)).toBe(offset);
});

test.each(vectors.invalidCursors)('reject invalid offset cursor %#', cursor => {
  expect(() => api.readCursorOffset(cursor)).toThrow(expect.objectContaining({ code: 'PAGINATION_CURSOR_INVALID' }));
});

test.each(vectors.windows)('offset window %#', ({ input, expected, error }) => {
  if (error) {
    expect(() => api.resolveConnectionWindow(input)).toThrow(expect.objectContaining({ code: error }));
  } else {
    expect(api.resolveConnectionWindow(input)).toEqual(expected);
  }
});

test.each(vectors.pages)('offset connection %#', ({ items, total, skip, take, expected }) => {
  const page = api.connectionFromOffsetPage({ items: Object.freeze(items), total }, skip, take);
  expect(page).toEqual(expected);
  expect(page.nodes).not.toBe(items);
});

test('reject invalid counts before issuing cursors', () => {
  const invalid = expect.objectContaining({ code: 'VALIDATION_FAILED' });
  for (const n of [-1, 0.1, NaN, Infinity, Number.MAX_SAFE_INTEGER + 1]) {
    expect(() => api.encodeOffsetCursor(n)).toThrow(invalid);
    expect(() => api.connectionFromOffsetPage({ items: [], total: n })).toThrow(invalid);
  }
  expect(() => api.connectionFromOffsetPage({ items: [1, 2] }, Number.MAX_SAFE_INTEGER)).toThrow(invalid);
  expect(() => api.resolveConnectionWindow({ limit: Infinity })).toThrow(invalid);
  expect(() => api.readCursorOffset(null)).toThrow(api.ApiQueryError);
});

test('walk a stable list both ways, including a partial first page', () => {
  const all = Array.from({ length: 19 }, (_, id) => ({ id }));
  const read = selection => {
    const { skip, take } = api.resolveConnectionWindow(selection);
    const items = all.slice(skip, skip + take);
    return api.connectionFromOffsetPage({ items, total: all.length }, skip, take);
  };
  let page = read({ first: 6 });
  const result = [...page.nodes];
  while (page.pageInfo.hasNextPage) {
    page = read({ first: 6, after: page.pageInfo.endCursor });
    result.push(...page.nodes);
    expect(result.length).toBeLessThanOrEqual(all.length);
  }
  expect(result).toEqual(all);
  const reverse = [];
  let before = page.pageInfo.endCursor;
  do {
    page = read({ last: 7, before });
    before = page.pageInfo.startCursor;
    reverse.unshift(...page.nodes);
    expect(reverse.length).toBeLessThan(all.length);
  } while (page.pageInfo.hasPreviousPage);
  expect(reverse).toEqual(all.slice(0, -1));
});

test('expose the same connection functions through ESM', async () => {
  const module = await import('../dist/index.js');
  const token = module.encodeOffsetCursor(21);
  expect(module.readCursorOffset(token)).toBe(21);
  expect(module.resolveConnectionWindow({ before: token })).toEqual({ skip: 1, take: 20 });
  expect(module.connectionFromOffsetPage(null).edges).toEqual([]);
});
