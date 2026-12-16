// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD
const api = require('../dist/index.cjs');
const { schema, cases } = require('../../../spec/query/vectors/queries.json');
const strict = require('../../../spec/query/vectors/validation.json');
const plain = value => JSON.parse(JSON.stringify(value));

const extended = require('../../../spec/query/vectors/extended.json');

test.each([...cases, ...strict, ...extended])('request %#', ({ params, expected, error, skip }) => {
  const run = () => api.toApiQuery(params, schema);
  if (error) {
    expect(run).toThrow(expect.objectContaining({ code: error }));
    return;
  }
  const query = run();
  expect(plain(query)).toEqual(expected);
  expect(api.toSkip(query)).toBe(skip);
});

test('scoped bindings survive stale cleanup, including reusing the same resolver', () => {
  const a = new api.DynamicQueryFields();
  const b = new api.DynamicQueryFields();
  const first = { resolve: jest.fn(() => ({ kind: 'NUMBER', filterable: true, sortable: false })) };
  const second = { resolve: () => ({ kind: 'STRING', filterable: false, sortable: true }) };
  const release = a.register('cf', first);
  const close = b.register('cf', second);
  expect(() => a.register('cf', second)).toThrow(/twice/);
  expect(() => a.register('CF', first)).toThrow(/prefix/);
  const filter = scope => api.parseFilter({ 'cf.rank': '3' }, { ...schema, dynamicFields: scope });
  const sort = scope => api.parseSort('cf.rank', { ...schema, dynamicFields: scope });
  expect(filter(a)).toMatchObject({ dynamic: { resource: 'sample', key: 'rank', prefix: 'cf' }, value: 3 });
  expect(first.resolve).toHaveBeenCalledWith('sample', 'rank');
  expect(() => filter(b)).toThrow(api.ApiQueryError);
  expect(() => sort(a)).toThrow(api.ApiQueryError);
  expect(sort(b)[0].dynamic.key).toBe('rank');
  expect(() => filter(undefined)).toThrow(api.ApiQueryError);
  release();
  expect(() => filter(a)).toThrow(api.ApiQueryError);
  const latest = a.register('cf', first);
  release();
  close();
  expect(a.get('cf')).toBe(first);
  expect(b.get('cf')).toBeUndefined();
  latest();
});

test('declared fields take precedence and invalid keys do not call the resolver', () => {
  const dynamicFields = new api.DynamicQueryFields();
  const resolve = jest.fn();
  dynamicFields.register('customer', { resolve });
  const local = { ...schema, dynamicFields };
  expect(api.parseFilter({ 'customer.name': 'a' }, local).dynamic).toBeUndefined();
  expect(api.parseSort('customer.name', local)[0].dynamic).toBeUndefined();
  for (const key of ['a.b', 'a-', '1', 'a'.repeat(65)]) {
    expect(api.findDynamicQueryField('customer.' + key, local)).toBeUndefined();
  }
  expect(resolve).not.toHaveBeenCalled();
});

test('checks metadata and publishes lists separately from scalar domain details', () => {
  expect(api.isApiQuerySchema(schema)).toBe(true);
  for (const invalid of [{ sortable: 'id' }, { kinds: { price: 'FLOAT' } }, { dynamicFields: {} },
                         { selectable: [5] }, { maxPageSize: 0.1 }]) {
    expect(api.isApiQuerySchema({ ...schema, ...invalid })).toBe(false);
  }
  let refusal;
  try { api.parseFilter({ blocked: 'hidden' }, schema); } catch (e) { refusal = e; }
  expect(api.isApiQueryError(refusal)).toBe(true);
  expect(api.isApiQueryError(refusal.toJSON())).toBe(false);
  expect(refusal.allowed).toEqual(schema.filterable);
  expect(Object.isFrozen(refusal.allowed)).toBe(true);
  expect(refusal.toJSON().details).toEqual({ field: 'blocked' });
});

test('projects only own keys and preserves relation order, nulls and input objects', () => {
  const customer = Object.freeze({ name: 'Ada', other: 2 });
  const row = Object.assign(Object.create({ id: 2 }), {
    customer, lines: [{ sku: 'A', cost: 5 }, null, { sku: 'B' }], constructor: { prototype: { key: 'ok' } }
  });
  const select = paths => api.applyProjection([row], { paths })[0];
  expect(select(['id', 'customer.name', 'lines.sku', 'lines.quantity'])).toEqual({
    customer: { name: 'Ada' }, lines: [{ sku: 'A' }, null, { sku: 'B' }]
  });
  for (const paths of [['customer', 'customer.name'], ['customer.name', 'customer']]) {
    expect(select(paths)).toEqual({ customer });
  }
  expect(select(['constructor.prototype.key'])).toEqual({ constructor: { prototype: { key: 'ok' } } });
  const clone = api.applyProjection([JSON.parse('{"__proto__":{"bad":1}}')], { paths: ['__proto__.bad'] })[0];
  expect(Object.getPrototypeOf(clone)).toBe(Object.prototype);
  expect(clone.bad).toBeUndefined();
});

test('applies path, width, byte, depth and offset limits', () => {
  const fail = code => expect.objectContaining({ code });
  api.validateQueryStringLength('é'.repeat(4096));
  expect(() => api.validateQueryStringLength('é'.repeat(4097))).toThrow(fail('VALIDATION_URI_TOO_LONG'));
  for (const fn of [api.parseSort, api.parseExpand, api.parseFields, api.parseSortFromLegacyOrder]) {
    expect(() => fn([[[[['id']]]]])).toThrow(api.ApiQueryError);
  }
  expect(() => api.parseFields({ a: { b: { c: true } } })).toThrow(fail('QUERY_FIELD_NOT_SELECTABLE'));
  expect(() => api.validateFilterLimits({ id: Array(201).fill('a') }, schema)).toThrow(fail('QUERY_FILTER_DEPTH_EXCEEDED'));
  expect(() => api.parseFilter({ $or: Array(21).fill({ id: 'a' }) }, schema)).toThrow(fail('QUERY_NESTING_LIMIT_EXCEEDED'));
  expect(api.resolveDefaultPageSize(0.5, 0.5)).toBe(1);
  expect(api.pageNumberFromOffset(20, 10)).toBe(3);
  expect(() => api.pageNumberFromOffset('2abc', 10)).toThrow(api.ApiQueryError);
  expect(() => api.pageNumberFromOffset(10000, 10)).toThrow(fail('QUERY_PAGE_LIMIT_EXCEEDED'));
  expect(() => api.resolveEffectiveSort([], { defaultSort: ['a','b','c','d'] })).toThrow(fail('QUERY_SORT_NOT_ALLOWED'));
});

test('converts an explicit legacy order only on request', () => {
  const order = { createdAt: 'DESC', name: 'ASC', unknownField: 'DESC' };
  const keys = api.parseSortFromLegacyOrder(order, schema);
  expect(api.formatSortKeys(keys)).toBe('-createdAt,name');
  expect(api.parseSortFromLegacyOrder({ id: 'ASC NULLS LAST' }, schema)).toEqual([{ field: 'id', direction: 'ASC' }]);
  expect(api.parseSortFromLegacyOrder({ unknownField: 'DESC' }, schema)).toEqual([]);
});
