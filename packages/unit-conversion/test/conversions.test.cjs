// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { convertUnits } = require('../dist/index.cjs');
const rows = require('../../../spec/unit-conversion/vectors/conversions.json');

test.each(rows)('$name', ({ value, fromFactor, toFactor, decimalPlaces, expected, code }) => {
  const convert = () => convertUnits(value, fromFactor, toFactor, decimalPlaces);
  if (code) expect(convert).toThrow(expect.objectContaining({ code }));
  else expect(convert()).toStrictEqual(expected);
});

test('rejects coercion and fractional scales', () => {
  for (const bad of [1, null, ['1'], 2n, { toString() { return '1'; } }]) {
    expect(() => convertUnits(bad, '1', '1', 0)).toThrow(expect.objectContaining({ code: 'UNIT_INVALID_QUANTITY' }));
    expect(() => convertUnits('1', bad, '1', 0)).toThrow(expect.objectContaining({ code: 'UNIT_INVALID_SOURCE_FACTOR' }));
    expect(() => convertUnits('1', '1', bad, 0)).toThrow(expect.objectContaining({ code: 'UNIT_INVALID_TARGET_FACTOR' }));
  }
  for (const bad of [1.1, '1', NaN, Infinity, null]) {
    expect(() => convertUnits('1', '1', '1', bad)).toThrow(expect.objectContaining({ code: 'UNIT_INVALID_SCALE' }));
  }
});

test('matches a rational calculation at every permitted scale', () => {
  for (let scale = 0; scale <= 6; scale++) {
    for (let source = 1; source <= 17; source++) {
      for (let target = 1; target <= 23; target++) {
        const { value } = convertUnits('-7.125', String(source), String(target), scale);
        const top = 7125n * BigInt(source) * 10n ** BigInt(scale);
        const bottom = 1000n * BigInt(target);
        const expected = (top * 2n + bottom) / (bottom * 2n);
        const [whole, fraction = ''] = value.split('.');
        expect(BigInt(whole + fraction.padEnd(scale, '0'))).toBe(-expected);
      }
    }
  }
});
