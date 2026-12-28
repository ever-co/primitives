// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { fitJsonList } = require('../dist/index.cjs');
const vectors = require('../../../spec/json-list-budget/vectors/ranges.json');

test.each(vectors)('$name', ({ sizes, budget, keep, expected, code }) => {
  Object.freeze(sizes);
  const call = () => fitJsonList(sizes, budget, keep);
  if (code) expect(call).toThrow(expect.objectContaining({ code }));
  else expect(call()).toStrictEqual(expected);
});

test('measures encoded values including quotes, escapes and multi-byte characters', () => {
  const values = ['a', '😊', '', '\t', '"', '\\', null, { a: 2 }, true, [3]];
  const sizes = values.map((value) => Buffer.byteLength(JSON.stringify(value)));
  expect(fitJsonList(sizes, 5)).toEqual({ start: 0, end: 1, bytes: 5 });
  for (const keep of ['head', 'tail']) {
    for (let budget = 0; budget <= Buffer.byteLength(JSON.stringify(values)) + 1; budget++) {
      let expected = null;
      for (let count = 1; count <= values.length; count++) {
        const start = keep === 'head' ? 0 : values.length - count;
        const end = start + count;
        const bytes = Buffer.byteLength(JSON.stringify(values.slice(start, end)));
        if (bytes <= budget) expected = { start, end, bytes };
      }
      expect(fitJsonList(sizes, budget, keep)).toStrictEqual(expected);
    }
  }
});

test('rejects invalid counts, budgets and directions even when no item would fit', () => {
  const invalid = (run) => expect(run).toThrow(expect.objectContaining({ code: 'JSON_LIST_INPUT_INVALID' }));
  for (const value of [NaN, Infinity, -Infinity, 0.1, '1', false, {}, undefined]) {
    invalid(() => fitJsonList([1, value], 0));
    invalid(() => fitJsonList([], value));
  }
  for (const sizes of [null, {}, '1', [null], Array(1)]) invalid(() => fitJsonList(sizes, 1));
  invalid(() => fitJsonList([], null, 'middle'));
});
