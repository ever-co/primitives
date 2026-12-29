// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { pickStockLayers } = require('../dist/index.cjs');
const { cases, invalid } = require('../../../spec/stock-layers/vectors/pick.json');
const refusal = expect.objectContaining({ code: 'STOCK_LAYERS_INVALID_INPUT' });

test.each(cases)('$name', ({ requested, available, picks, uncovered }) => {
  expect(pickStockLayers(requested, Object.freeze([...available]))).toEqual({ picks, uncovered });
});

test.each(invalid)('reject invalid quantity %# for either side, including unused layers', value => {
  expect(() => pickStockLayers(value, [])).toThrow(refusal);
  expect(() => pickStockLayers('1', ['1', value])).toThrow(refusal);
});

test('reject non-string quantities, holes and getters without invoking them', () => {
  const accessor = Object.defineProperty([], 0, { get() { throw new Error('unexpected read'); } });
  for (const list of [null, {}, '1', [1], [1n], [null], [new String('1')], Array(1), accessor]) {
    expect(() => pickStockLayers('1', list)).toThrow(refusal);
  }
  expect(() => pickStockLayers(1, ['1'])).toThrow(refusal);
});

test('many equal layers preserve the final millionth', () => {
  const request = '9007199254.740993';
  const layers = Array(5000).fill('2000000');
  const result = pickStockLayers(request, layers);
  expect(result.picks).toHaveLength(4504);
  expect(result.picks.slice(0, -1)).toEqual(layers.slice(0, 4503));
  expect(result.picks.at(-1)).toBe('1199254.740993');
  expect(result.uncovered).toBe('0');
});
